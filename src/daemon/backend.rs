use std::{
    cell::RefCell,
    io,
    os::unix::process::CommandExt,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

use nix::{
    errno::Errno,
    libc,
    sys::signal::{self, Signal},
    unistd::Pid,
};

use crate::daemon::{
    config::Config,
    media_info::{MediaType, Resolution},
    service,
    state::{NodeTable, Wallpaper},
};

thread_local! {
    static CHILD: RefCell<Option<Child>> = RefCell::new(None);
}

pub(crate) fn is_running() -> bool {
    CHILD.with_borrow(|child| child.is_some())
}

pub(crate) fn run(config: &Config, node_table: &NodeTable, wallpaper: &mut Wallpaper) -> io::Result<()> {
    stop();

    assert!(wallpaper.path().is_file());

    CHILD.with_borrow_mut(|opt| -> io::Result<()> {
        let media_type = wallpaper.get_or_update_media_type();

        let media_type_str = match media_type {
            Some(MediaType::Image) => "image",
            Some(MediaType::Video) => "video",
            None                   => "unknown",
        };

        let command = match media_type {
            Some(MediaType::Image) => config.images_command(),
            Some(MediaType::Video) => config.video_command(),
            None                   => config.images_command().or(config.video_command()),
        };

        let Some(command) = command else {
            eprintln!("Backend ran with 'none' command for '{media_type_str}' type");
            *opt = None;
            return Ok(());
        };

        let mode = wallpaper.get_mode(node_table);

        let image_res = wallpaper.get_or_update_resolution()
            .unwrap_or_else(|| Resolution::new(0, 0));

        let display_res = service::get_display_resolution(None)
            .unwrap_or_else(|_| Resolution::new(0, 0));

        let child = Command::new("sh")
            .arg("-c")
            .arg(command)
            // Создаём новую группу и делаем процесс child лидером этой группы. Это необходимо для
            // корректного kill всех дочерних процессов - чтобы ничего не осталось висеть в фоне.
            .process_group(0)
            .env("FILE_PATH",     wallpaper.path().as_ref())
            .env("MEDIA_TYPE",    media_type_str)
            .env("FIT_MODE",      mode.fit_mode.to_string())
            .env("ALIGNMENT",     mode.alignment.to_string())
            .env("IMAGE_WIDTH",   image_res.width.to_string())
            .env("IMAGE_HEIGHT",  image_res.height.to_string())
            .env("SCREEN_WIDTH",  display_res.width.to_string())
            .env("SCREEN_HEIGHT", display_res.height.to_string())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()?;

        *opt = Some(child);
        println!("Process started: {command}");
        println!("Wallpaper used: {}", wallpaper.path().display());

        Ok(())
    })?;

    Ok(())
}

const GROUP_WAIT_TIMEOUT: Duration = Duration::from_secs(5);
const GROUP_CHECK_PERIOD: Duration = Duration::from_millis(50);

pub fn stop() {
    CHILD.with_borrow_mut(|opt| {
        let Some(mut child) = opt.take() else {
            return;
        };

        let group_pid = Pid::from_raw(i32::try_from(child.id()).expect("pid isn't fits in i32"));

        if kill_group_with_sigterm(group_pid).is_err() {
            reap(&mut child);
            return;
        }

        if wait_group(&mut child, group_pid).is_err() {
            kill_group_with_sigkill(group_pid);
        }

        reap(&mut child);
        println!("Child process stopped");
    });
}

fn kill_group_with_sigterm(group_pid: Pid) -> Result<(), ()> {
    match signal::killpg(group_pid, Signal::SIGTERM) {
        Ok(()) => Ok(()),

        Err(Errno::ESRCH) => Err(()), // Все процессы в группе уже завершились

        Err(errno) => {
            eprintln!("killpg(SIGTERM) failed: {errno}");
            Err(())
        }
    }
}

fn kill_group_with_sigkill(group_pid: Pid) {
    match signal::killpg(group_pid, Signal::SIGKILL) {
        Ok(()) => {}
        Err(Errno::ESRCH) => {}
        Err(errno) => eprintln!("killpg(SIGKILL) failed: {errno}"),
    }
}

fn wait_group(child: &mut Child, pgid: Pid) -> Result<(), ()> {
    let deadline = Instant::now() + GROUP_WAIT_TIMEOUT;

    loop {
        // Завершаем лидера, если он зомби, иначе группа не опустеет
        let _ = child.try_wait();

        match is_group_alive(pgid) {
            Ok(true) => {}

            Ok(false) => {
                return Ok(());
            }

            Err(errno) => {
                eprintln!("is_group_alive check failed: {errno}");
                return Ok(());
            }
        }

        if Instant::now() >= deadline {
            return Err(());
        }

        std::thread::sleep(GROUP_CHECK_PERIOD);
    }
}

fn reap(child: &mut Child) {
    match child.wait() {
        Ok(status) if !status.success() => eprintln!("child exited with status: {status}"),
        Ok(_) => {}
        Err(err) => eprintln!("wait() failed: {err}"),
    }
}

fn is_group_alive(group_pid: Pid) -> Result<bool, Errno> {
    let ret = unsafe { libc::killpg(group_pid.as_raw(), 0) };

    if ret == 0 {
        Ok(true)
    } else {
        match Errno::last() {
            Errno::ESRCH => Ok(false),
            Errno::EPERM => Ok(true),
            errno        => Err(errno),
        }
    }
}
