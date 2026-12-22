use std::{
    env,
    error::Error,
    io::{self, BufRead, BufReader, BufWriter, ErrorKind, IsTerminal},
    os::unix::net::UnixStream,
    path::Path,
    process::exit,
};

use clap::{CommandFactory, Parser};
use clap_complete::CompleteEnv;

use ywpm::{
    cli::{ClientCli, ClientSubcommand}, localized, util::{self, ReadWriteError, ReadWriteResult},
};

fn main() -> Result<(), Box<dyn Error>> {
    CompleteEnv::with_factory(ClientCli::command).complete();

    let cli = ClientCli::parse();

    let socket_path = cli.socket_path.unwrap_or_else(util::get_socket_path);

    let mut stream = connect_to_socket(socket_path)?;

    let confirmed = cli.skip_confirmation || !io::stdin().is_terminal() || confirm_removing_and_clearing(&cli.subcommand);

    if confirmed {
        write_args(&mut stream)?;
        let result = read_response(&mut stream);

        if let Err(ReadWriteError::Io(ref io_error)) = result
            && io_error.kind() == ErrorKind::UnexpectedEof
        {
            eprintln!("{}", localized!(
                "Unexpected end of data. Probably a server error. See: systemctl --user status ywpmd.service",
                "Неожиданный конец данных. Вероятно, ошибка на сервере. Посмотрите: systemctl --user status ywpmd.service"
            ));
            exit(1);

        } else {
            result?;
        }

    } else {
        util::write_bool(&mut stream, false)?;
    }

    Ok(())
}

fn connect_to_socket(socket_path: impl AsRef<Path>) -> io::Result<UnixStream> {
    let result = UnixStream::connect(socket_path);

    if let Err(ref io_err) = result
        && io_err.kind() == ErrorKind::NotFound
    {
        eprintln!("{}", localized!(
            "ywpmd is not running. Try: systemctl --user start ywpmd.service",
            "ywpmd не запущен. Попробуйте: systemctl --user start ywpmd.service"
        ));

        exit(1);
    }

    result
}

#[rustfmt::skip]
fn confirm_removing_and_clearing(subcommand: &ClientSubcommand) -> bool {
    match subcommand {
        ClientSubcommand::RemoveNodes { .. } |
        ClientSubcommand::RemoveFromGroup { .. } => confirm(
            "Do you really want to remove wallpapers from database?",
            "Вы действительно хотите удалить обои из базы данных?"
        ),

        ClientSubcommand::RemoveGroup { .. } => confirm(
            "Do you really want to remove group from database?",
            "Вы действительно хотите удалить группу из базы данных?"
        ),

        ClientSubcommand::ClearNodes { .. } => confirm(
            "Do you really want to remove all data from database?",
            "Вы действительно хотите удалить все данные из базы данных?"
        ),

        ClientSubcommand::ClearGroup { .. } => confirm(
            "Do you really want to remove all group's data?",
            "Вы действительно хотите удалить все данные группы?"
        ),

        _ => true,
    }
}

fn confirm(en_msg: &str, ru_msg: &str) -> bool {
    let message = localized!(en_msg, ru_msg);

    eprint!("{message} [Y/n]: ");

    for result in io::stdin().lock().lines() {
        if let Ok(line) = result {
            match line.trim().to_lowercase().as_str() {
                "y" | "yes" | "" => {
                    return true;
                }

                "n" | "no" => {
                    eprintln!("{}", localized!("Aborted", "Прервано"));
                    return false;
                }

                _ => {}
            }
        }

        eprint!("{message} [Y/n]: ");
    }

    false
}

fn write_args(stream: &mut UnixStream) -> Result<(), Box<dyn Error>> {
    let mut writer = BufWriter::new(stream);
    util::write_bool(&mut writer, true)?;
    util::write_string(&mut writer, env::current_dir()?.to_str().unwrap_or_default())?;
    util::write_string_vec(&mut writer, &env::args().collect())?;
    util::write_u16(&mut writer, util::get_terminal_width())?;
    Ok(())
}

fn read_response(stream: &mut UnixStream) -> ReadWriteResult<()> {
    let mut stream = BufReader::new(stream);

    let warning = util::read_string(&mut stream)?;
    eprint!("{warning}");

    let action_result = util::read_response(&mut stream)?;

    match action_result {
        Ok(success) => {
            print!("{success}");
            Ok(())
        }

        Err(error) => {
            eprintln!("{error}");
            exit(1);
        }
    }
}
