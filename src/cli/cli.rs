use std::path::{Path, PathBuf};

use clap::{ArgAction, Parser, ValueHint};
use indoc::indoc;

use crate::localized;
use super::{ArgParseError, subcommand::ClientSubcommand};

#[derive(Debug, Parser)]
#[command(
    name = "ywpm",
    about = localized!(
        "Desktop wallpaper management utility",
        "Утилита управления обоями рабочего стола"
    ),
    long_about = None,
    version,
    term_width = 80,
    disable_help_flag = true,

    help_template = localized!(
        indoc! {"
            {about-with-newline}
            Usage: {usage}

            {all-args}
        "},
        indoc! {"
            {about-with-newline}
            Использование: {usage}

            {all-args}
        "}
    )
)]
pub struct ClientCli {
    #[arg(
        short, long, global = true,
        action = ArgAction::Help,
        help = localized!(
            "Show this help",
            "Показать эту справку"
        )
    )]
    pub help: Option<bool>,

    #[arg(
        short = 'y',
        global = true,
        help = localized!(
            "Do not ask for confirmation before removing wallpapers/groups from config",
            "Не спрашивать подтверждение перед удалением обоев/групп из конфига"
        )
    )]
    pub skip_confirmation: bool,

    #[arg(
        short = 'v',
        long = "verbose",
        global = true,
        help = localized!(
            "Verbose output (for 'get', 'list' and 'find-non-fitting')",
            "Подробный вывод (для 'get', 'list' и 'find-non-fitting')"
        )
    )]
    pub is_verbose: bool,

    #[arg(
        long = "socket",
        global = true,
        value_hint = ValueHint::FilePath,
        help = localized!(
            "Socket for connecting to the server",
            "Сокет для подключения к серверу"
        )
    )]
    pub socket_path: Option<PathBuf>,

    #[command(subcommand)]
    pub subcommand: ClientSubcommand,
}

impl ClientCli {
    pub fn canonicalize_paths(&mut self, cwd: impl AsRef<Path>) -> Result<(), ArgParseError> {
        self.subcommand.canonicalize_paths(cwd)
    }
}
