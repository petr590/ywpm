use std::{fmt::{self, Display, Formatter}, str::FromStr};

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Eq, PartialEq, Hash, Clone, Serialize, Deserialize)]
pub(crate) struct Resolution {
    pub width: u32,
    pub height: u32,
}

impl Display for Resolution {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}", self.width, self.height)
    }
}

impl FromStr for Resolution {
    type Err = ResolutionParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let (part1, part2) = input.split_once('x').ok_or_else(|| ResolutionParseError::new(input))?;

        let width = part1.parse().map_err(|_| ResolutionParseError::new(input))?;
        let height = part2.parse().map_err(|_| ResolutionParseError::new(input))?;

        Ok(Self { width, height })
    }
}

impl Resolution {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// Быстрое сравнение двух [Resolution] на равенство соотношений.
    pub fn ratio_equals(&self, other: &Resolution) -> bool {
        self.width * other.height == self.height * other.width
    }

    /// Создаёт строку вида `{w}:{h}`, где `w / h` - несократимая дробь, и `w / h = width / height`.
    /// Иными словами, представляет [Resolution] как дробь, сокращает её и записывает в строку.
    pub fn ratio_str(&self) -> String {
        let gcd = gcd(self.width, self.height);

        let w = if gcd > 1 { self.width / gcd } else { self.width };
        let h = if gcd > 1 { self.height / gcd } else { self.height };

        format!("{w}:{h}")
    }

    /// Считает разницу между двумя прямоугольниками. Прямоугольник `self` (картинка) масштабируем
    /// и обрезаем по прямоугольнику `other` (экран). Далее считаем сколько процентов занимают
    /// обрезанные части от исходной картинки а также смотрим, выше она или шире, чем экран.
    ///
    /// Возвращает кортеж:
    /// - Первое число - разница в процентах по площади (может быть больше 100)
    /// - Второй bool - `true`, если `self` шире чем `other`, иначе `false`
    pub fn calculate_difference_in_percent(&self, other: &Resolution) -> (u32, bool) {
        let a = self.width * other.height;
        let b = self.height * other.width;

        if a > b {
            // self wider than other
            (div_round(100 * (a - b), b), true)
        } else {
            (div_round(100 * (b - a), a), false)
        }
    }
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let tmp = b;
        b = a % b;
        a = tmp;
    }
    a
}

fn div_round(a: u32, b: u32) -> u32 {
    (a + b / 2) / b
}

#[derive(Debug, Error)]
#[error("invalid resolution: '{input}'")]
pub struct ResolutionParseError {
    input: String
}

impl ResolutionParseError {
    fn new(input: impl Into<String>) -> Self {
        Self { input: input.into() }
    }
}