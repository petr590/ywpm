use std::path::PathBuf;

use clap::Parser;

use crate::localized;

#[derive(Parser)]
#[command(
    name = "ywpmd",
    about = localized!(
        "Daemon of desktop wallpaper management utility",
        "Демон утилиты управления обоями рабочего стола"
    ),
)]
pub struct DaemonCli {
    #[arg(
        long = "boot",
        help = localized!(
            "The first launch after the last boot",
            "Первый запуск после последней загрузки"
        )
    )]
    pub is_boot: bool,

    #[arg(
        long = "socket",
        help = localized!(
            "Socket for client connecting",
            "Сокет для подключения клиента"
        )
    )]
    pub socket_path: Option<PathBuf>,
}