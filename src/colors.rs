use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Colour {
    Black = 0,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
    Brown,
}

impl Colour {
    pub fn fg(self) -> String {
        if self < Colour::Brown {
            match self {
                Colour::Black => 30,
                Colour::Red => 31,
                Colour::Green => 32,
                Colour::Yellow => 33,
                Colour::Blue => 34,
                Colour::Magenta => 35,
                Colour::Cyan => 36,
                Colour::White => 37,
                Colour::BrightBlack => 90,
                Colour::BrightRed => 91,
                Colour::BrightGreen => 92,
                Colour::BrightYellow => 93,
                Colour::BrightBlue => 94,
                Colour::BrightMagenta => 95,
                Colour::BrightCyan => 96,
                Colour::BrightWhite => 97,
                _ => panic!(),
            }
            .to_string()
        } else {
            format!(
                "38;2;{}",
                match self {
                    Self::Brown => "139;69;19",
                    _ => panic!(),
                }
            )
        }
    }
    pub fn bg(self) -> String {
        if self < Colour::Brown {
            match self {
                Colour::Black => 40,
                Colour::Red => 41,
                Colour::Green => 42,
                Colour::Yellow => 43,
                Colour::Blue => 44,
                Colour::Magenta => 45,
                Colour::Cyan => 46,
                Colour::White => 47,
                Colour::BrightBlack => 100,
                Colour::BrightRed => 101,
                Colour::BrightGreen => 102,
                Colour::BrightYellow => 103,
                Colour::BrightBlue => 104,
                Colour::BrightMagenta => 105,
                Colour::BrightCyan => 106,
                Colour::BrightWhite => 107,
                _ => panic!(),
            }
            .to_string()
        } else {
            format!(
                "48;2;{}",
                match self {
                    Self::Brown => "139;69;19",
                    _ => panic!(),
                }
            )
        }
    }
}

pub trait ApplyColour<C, D>: std::fmt::Display {
    fn colour_fg(&self, colour: C) -> String;
    fn colour_bg(&self, colour: C) -> String;
    fn colour(&self, colours: D) -> String;
}

impl<T: std::fmt::Display + ?Sized> ApplyColour<Colour, ColourDouble> for T {
    fn colour_fg(&self, colour: Colour) -> String {
        format!("\u{1b}[{}m{}\u{1b}[37m", colour.fg(), self)
    }
    fn colour(&self, colours: ColourDouble) -> String {
        format!(
            "\u{1b}[{}m\u{1b}[{}m{}\u{1b}[37m\u{1b}[40m",
            colours.fg.fg(),
            colours.bg.bg(),
            self
        )
    }

    fn colour_bg(&self, colour: Colour) -> String {
        format!("\u{1b}[{}m{}\u{1b}[40m", colour.bg(), self)
    }
}
#[derive(Copy, Clone)]
pub struct ColourDouble {
    fg: Colour,
    bg: Colour,
}

impl From<(Colour, Colour)> for ColourDouble {
    fn from(value: (Colour, Colour)) -> Self {
        ColourDouble {
            fg: value.0,
            bg: value.1,
        }
    }
}

impl From<Colour> for ColourDouble {
    fn from(value: Colour) -> Self {
        ColourDouble {
            fg: value,
            bg: DEFAULT_BG,
        }
    }
}

impl std::default::Default for ColourDouble {
    fn default() -> Self {
        Self {
            fg: Colour::White,
            bg: Colour::Black,
        }
    }
}
