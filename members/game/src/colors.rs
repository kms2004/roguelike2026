use crate::prelude::*;

pub const ERROR_COLOUR: ColourDouble = ColourDouble::new(Colour::Red, Colour::Black);
pub const NOTIF_COLOUR: ColourDouble = ColourDouble::new(Colour::BrightYellow, Colour::Black);
pub const SUCCESS_COLOUR: ColourDouble = ColourDouble::new(Colour::BrightGreen, Colour::Black);

pub static MONO_TEXT: ColourDouble = ColourDouble {
    fg: Colour::White,
    bg: Colour::Black,
};

#[derive(Clone, Debug, Copy, PartialEq, Eq, PartialOrd, Ord)]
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
    pub fn fg(self) -> &'static str {
        match self {
            Colour::Black => "30",
            Colour::Red => "31",
            Colour::Green => "32",
            Colour::Yellow => "33",
            Colour::Blue => "34",
            Colour::Magenta => "35",
            Colour::Cyan => "36",
            Colour::White => "37",
            Colour::BrightBlack => "90",
            Colour::BrightRed => "91",
            Colour::BrightGreen => "92",
            Colour::BrightYellow => "93",
            Colour::BrightBlue => "94",
            Colour::BrightMagenta => "95",
            Colour::BrightCyan => "96",
            Colour::BrightWhite => "97",
            Colour::Brown => "38;2;139;69;19",
        }
    }
    pub fn bg(self) -> &'static str {
        match self {
            Colour::Black => "40",
            Colour::Red => "41",
            Colour::Green => "42",
            Colour::Yellow => "43",
            Colour::Blue => "44",
            Colour::Magenta => "45",
            Colour::Cyan => "46",
            Colour::White => "47",
            Colour::BrightBlack => "100",
            Colour::BrightRed => "101",
            Colour::BrightGreen => "102",
            Colour::BrightYellow => "103",
            Colour::BrightBlue => "104",
            Colour::BrightMagenta => "105",
            Colour::BrightCyan => "106",
            Colour::BrightWhite => "107",
            Colour::Brown => "48;2;139;69;19",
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
#[derive(Copy, Debug, Clone, PartialEq)]
pub struct ColourDouble {
    fg: Colour,
    bg: Colour,
}

impl ColourDouble {
    pub const fn new(fg: Colour, bg: Colour) -> Self {
        ColourDouble { fg, bg }
    }
    pub const fn from_bg(colour: Colour) -> ColourDouble {
        ColourDouble {
            fg: Colour::White,
            bg: colour,
        }
    }
    pub const fn with_bg(&self, bg: Colour) -> ColourDouble {
        let mut ret = *self;
        ret.bg = bg;
        ret
    }
}

impl From<(Colour, Colour)> for ColourDouble {
    fn from(value: (Colour, Colour)) -> Self {
        ColourDouble {
            fg: value.0,
            bg: value.1,
        }
    }
}

impl std::fmt::Display for Colour {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Colour::Black => "Black ",
                Colour::Red => "Red ",
                Colour::Green => "Green ",
                Colour::Yellow => "Yellow ",
                Colour::Blue => "Blue ",
                Colour::Magenta => "Magenta ",
                Colour::Cyan => "Cyan ",
                Colour::White => "White ",
                Colour::BrightBlack => "BrightBlack ",
                Colour::BrightRed => "BrightRed ",
                Colour::BrightGreen => "BrightGreen ",
                Colour::BrightYellow => "BrightYellow ",
                Colour::BrightBlue => "BrightBlue ",
                Colour::BrightMagenta => "BrightMagenta ",
                Colour::BrightCyan => "BrightCyan ",
                Colour::BrightWhite => "BrightWhite ",
                Colour::Brown => "Brown ",
            }
        )
    }
}

impl std::fmt::Display for ColourDouble {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.fg, self.bg)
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
            fg: DEFAULT_FG,
            bg: DEFAULT_BG,
        }
    }
}

impl TryFrom<&str> for Colour {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Ok(match value {
            "black" => Colour::Black,
            "red" => Colour::Red,
            "green" => Colour::Green,
            "yellow" => Colour::Yellow,
            "blue" => Colour::Blue,
            "magenta" => Colour::Magenta,
            "cyan" => Colour::Cyan,
            "white" => Colour::White,
            "brightBlack" => Colour::BrightBlack,
            "brightRed" => Colour::BrightRed,
            "brightGreen" => Colour::BrightGreen,
            "brightYellow" => Colour::BrightYellow,
            "brightBlue" => Colour::BrightBlue,
            "brightMagenta" => Colour::BrightMagenta,
            "brightCyan" => Colour::BrightCyan,
            "brightWhite" => Colour::BrightWhite,
            "brown" => Colour::Brown,
            ":default" => DEFAULT_BG,
            _ => return Err(()),
        })
    }
}

impl TryFrom<[String; 2]> for ColourDouble {
    type Error = ();

    fn try_from(value: [String; 2]) -> Result<Self, Self::Error> {
        if let Some(fg) = value.get(0)
            && let Some(bg) = value.get(1)
        {
            Ok(ColourDouble {
                fg: match fg.as_str() {
                    "black" => Colour::Black,
                    "red" => Colour::Red,
                    "green" => Colour::Green,
                    "yellow" => Colour::Yellow,
                    "blue" => Colour::Blue,
                    "magenta" => Colour::Magenta,
                    "cyan" => Colour::Cyan,
                    "white" => Colour::White,
                    "brightblack" => Colour::BrightBlack,
                    "brightred" => Colour::BrightRed,
                    "brightgreen" => Colour::BrightGreen,
                    "brightyellow" => Colour::BrightYellow,
                    "brightblue" => Colour::BrightBlue,
                    "brightmagenta" => Colour::BrightMagenta,
                    "brightcyan" => Colour::BrightCyan,
                    "brightwhite" => Colour::BrightWhite,
                    "brown" => Colour::Brown,
                    ":default" => DEFAULT_BG,
                    _ => return Err(()),
                },
                bg: match bg.as_str() {
                    "black" => Colour::Black,
                    "red" => Colour::Red,
                    "green" => Colour::Green,
                    "yellow" => Colour::Yellow,
                    "blue" => Colour::Blue,
                    "magenta" => Colour::Magenta,
                    "cyan" => Colour::Cyan,
                    "white" => Colour::White,
                    "brightblack" => Colour::BrightBlack,
                    "brightred" => Colour::BrightRed,
                    "brightgreen" => Colour::BrightGreen,
                    "brightyellow" => Colour::BrightYellow,
                    "brightblue" => Colour::BrightBlue,
                    "brightmagenta" => Colour::BrightMagenta,
                    "brightcyan" => Colour::BrightCyan,
                    "brightwhite" => Colour::BrightWhite,
                    "brown" => Colour::Brown,
                    ":default" => DEFAULT_BG,
                    _ => return Err(()),
                },
            })
        } else {
            Err(())
        }
    }
}

impl TryFrom<String> for Colour {
    type Error = ();

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Colour::try_from(value.as_str())
    }
}
