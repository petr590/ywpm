use std::{env, io::{self, ErrorKind}, path::Path, sync::LazyLock};
use crossterm::terminal;

pub fn get_terminal_width() -> u16 {
    terminal::size()
        .map(|(w, _h)| w)
        .unwrap_or(80)
}

pub static IS_RU: LazyLock<bool> = LazyLock::new(|| env::var("LANG").unwrap_or_default().to_ascii_lowercase().starts_with("ru"));

/// Добавляет путь к ошибке, если вид ошибки равен [ErrorKind::NotFound].
/// Иначе, возвращает ту же самую ошибку.
pub(crate) fn add_path_for_not_found_error(error: io::Error, path: impl AsRef<Path>) -> io::Error {
    if error.kind() == ErrorKind::NotFound {
        io::Error::new(ErrorKind::NotFound, format!("No such file or directory: {}", path.as_ref().display()))
    } else {
        error
    }
}