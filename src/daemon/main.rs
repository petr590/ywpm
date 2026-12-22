use clap::Parser;
use nix::{
    errno::Errno,
    poll::{self, PollFd, PollFlags, PollTimeout},
    sys::{
        signal::{SigSet, Signal},
        signalfd::{SfdFlags, SignalFd},
    },
};
use scopeguard::{defer, guard};
use sd_notify::NotifyState;

use std::{
    error::Error,
    io::{self, BufReader, BufWriter, ErrorKind},
    os::{fd::AsFd, unix::net::{UnixListener, UnixStream}},
    path::Path,
};

use ywpm::{
    cli::ClientCli,
    core::{ActionPerformError, Warning},
    daemon::{DaemonCli, UpdateInterval, backend, config::Config, service::{self, state_io, wallpaper}, state::State},
    util::{self, ReadWriteError},
};

fn main() -> Result<(), Box<dyn Error>> {
    let paths = util::get_config_paths();
    let (config, path) = Config::read_first_existing(&paths)?;

    println!("Config path: {}", path.display());
    println!("State path: {}", config.state_path().display());

    let state = state_io::read_or_create_empty(config)?;

    let mut state = guard(state, |mut state| {
        if let Err(err) = state_io::write(state.normalize()) {
            eprintln!("Error while writing config: {}", err.to_string());
        }
    });

    let cli = DaemonCli::parse();
    restore_or_set_random(&cli, &mut state)?;

    let socket_path = cli.socket_path.unwrap_or_else(util::get_socket_path);
    let result = main_loop(&mut state, &socket_path);
    
    result
}

fn restore_or_set_random(cli: &DaemonCli, state: &mut State) -> Result<(), ActionPerformError> {
    let mut warning = Warning::new();

    if cli.is_boot && state.config.update_interval() == UpdateInterval::EveryBoot
        || state.get_timeout() == PollTimeout::ZERO
    {
        if !state.nodes.is_empty() {
            wallpaper::set_random(state, &mut warning)?;
        }
        
    } else {
        wallpaper::restore(state, &mut warning)?;
    }

    eprint!("{warning}");
    Ok(())
}

fn main_loop(state: &mut State, socket_path: &Path) -> Result<(), Box<dyn Error>> {
    println!("Connecting to socket: '{}'...", socket_path.display());

    let listener = UnixListener::bind(socket_path)?;
    defer! { let _ = std::fs::remove_file(socket_path); };

    listener.set_nonblocking(true)?;

    let signal_fd = get_signal_fd()?;
    
    defer! { backend::stop(); };

    println!("Daemon started. Waiting for events...");
    let _ = sd_notify::notify(&[NotifyState::Ready]);

    loop {
        let mut poll_fds = [
            PollFd::new(listener.as_fd(), PollFlags::POLLIN),
            PollFd::new(signal_fd.as_fd(), PollFlags::POLLIN),
        ];

        match poll::poll(&mut poll_fds, state.get_timeout()) {
            Ok(0) => {
                println!("\nTimeout reached! Updating wallpaper...");

                let mut warning = Warning::new();
                wallpaper::set_random(state, &mut warning)?;
                eprint!("{warning}");
            }

            Ok(_) => {
                let listener_poll_fd = &poll_fds[0];
                let signal_poll_fd = &poll_fds[1];

                if listener_poll_fd.revents().is_some_and(|revents| revents.contains(PollFlags::POLLIN)) {
                    accept_client(&listener, state);
                }

                if signal_poll_fd.revents().is_some_and(|revents| revents.contains(PollFlags::POLLIN)) {
                    break;
                }
            }

            Err(nix::errno::Errno::EINTR) => {
                println!("\npoll returned EINTR. Retrying...");
                continue;
            }

            Err(errno) => {
                eprintln!("\nPoll error: {errno}");
                return Err(Box::new(io::Error::new(ErrorKind::Other, errno)));
            }
        }
    }

    println!("Daemon stopped");
    Ok(())
}

fn get_signal_fd() -> Result<SignalFd, Errno> {
    let mut mask = SigSet::empty();
    mask.add(Signal::SIGINT);
    mask.add(Signal::SIGTERM);
    mask.thread_block()?;

    Ok(SignalFd::with_flags(&mask, SfdFlags::SFD_NONBLOCK)?)
}

fn accept_client(listener: &UnixListener, state: &mut State) {
    match listener.accept() {
        Ok((stream, _)) => match handle_client(stream, state) {
            Ok(()) => {}
            Err(rw_err) => eprintln!("Client handle error: {rw_err}"),
        },

        Err(io_err) if io_err.kind() == ErrorKind::WouldBlock => {}
        Err(io_err) => eprintln!("Accept I/O error: {io_err}"),
    }
}

fn handle_client(mut stream: UnixStream, state: &mut State) -> Result<(), ReadWriteError> {
    let mut reader = BufReader::new(&mut stream);

    if !util::read_bool(&mut reader)? {
        return Ok(());
    }

    let cwd = util::read_string(&mut reader)?;
    let args = util::read_string_vec(&mut reader)?;
    let term_width = util::read_u16(&mut reader)?;

    let mut writer = BufWriter::new(&mut stream);

    match ClientCli::try_parse_from(&args) {
        Ok(mut cli) => {
            if cli.subcommand.changes_state() {
                println!("Command: {}", args.join(" "))
            }

            let mut warning = Warning::new();

            let result = cli
                .canonicalize_paths(&cwd)
                .map_err(|err| ActionPerformError::new(err.message()))
                .and_then(|()| service::perform_action_and_update_config(cli.subcommand, state, cli.is_verbose, term_width, &mut warning));

            util::write_string(&mut writer, warning.message())?;

            match result {
                Ok(success) => util::write_ok(&mut writer, success)?,
                Err(error) => util::write_error(&mut writer, error.message())?,
            }
        }

        Err(error) => {
            util::write_error(&mut writer, &error.render().to_string())?;
        }
    }

    Ok(())
}