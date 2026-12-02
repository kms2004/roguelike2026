use crate::prelude::*;

/// Used for spawning new environment elements
/// By adding a position u can create a EnvRef from it
#[derive(Clone, Debug)]
pub struct EnvironmentPreset {
    name: String,
    /// currently hot-loading is considered, thus it stays for the main gameloop.
    /// defines the resulting struct
    kind: EnvKind,
    /// some objects can have a number of those
    chars: Vec<char>,
    /// colours are currently remaining to be singular per object
    colour: ColourDouble,
    /// inventory table (random or static)
    inv: Option<InvPKey>,
}

#[derive(Debug)]
pub enum PlacingError {
    PositionTaken,
    ParameterError,
    PresetNotFound,
}

impl EnvironmentPreset {
    pub fn set_kind(&mut self, kind: EnvKind) {
        self.kind = kind;
    }
    pub fn set_chars(&mut self, chars: &[char]) {
        self.chars.clear();
        self.chars.extend_from_slice(chars);
    }
    pub fn set_colour(&mut self, colour: ColourDouble) {
        self.colour = colour;
    }
    pub fn set_inv(&mut self, inv: Option<InvPKey>) {
        self.inv = inv;
    }
}

impl Reflection for EnvironmentPreset {
    fn reflect() -> &'static str {
        "EnvironmentPreset"
    }
}

impl std::fmt::Display for EnvironmentPreset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "kind: {}, chars: {}, colours: {}",
            self.kind,
            self.chars
                .iter()
                .map(|x| format!("{}", x))
                .collect::<Vec<String>>()
                .join(" "),
            self.colour
        )
    }
}

impl std::default::Default for EnvironmentPreset {
    fn default() -> Self {
        Self {
            name: "placeholder".to_string(),
            // object_id: "base/wall".to_string(),
            kind: Default::default(),
            chars: vec!['#'],
            colour: Default::default(),
            inv: None,
        }
    }
}

/// Kind of an environment object used with 'EnvironmentPreset' to create new objects.
#[derive(Clone, Debug, Default)]
pub enum EnvKind {
    #[default]
    Wall,
    Door,
    Chest,
}

impl std::fmt::Display for EnvKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                EnvKind::Wall => "Wall",
                EnvKind::Door => "Door",
                EnvKind::Chest => "Chest",
            }
        )
    }
}

impl TryFrom<&str> for EnvKind {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Ok(match value.to_lowercase().as_str() {
            "door" => EnvKind::Door,
            "wall" | ":default" => EnvKind::Wall,
            "chest" => EnvKind::Chest,
            _ => return Err(()),
        })
    }
}

impl TryFrom<String> for EnvKind {
    type Error = ();

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.as_str().try_into()
    }
}

impl IndexElement<EnvironmentPreset> {
    pub fn build(
        &self,
        pos: impl Into<Vec2>,
        world_ref: &WorldRef,
    ) -> Result<EnvRef, PlacingError> {
        let pos = pos.into();
        Ok(match self.object.kind {
            EnvKind::Wall => {
                if let Some(char) = self.object.chars.get(0) {
                    Wall::new(pos, *char, self.object.colour).into_ref()
                } else {
                    return Err(PlacingError::ParameterError);
                }
            }
            EnvKind::Door => {
                if let Some(char0) = self.object.chars.get(0)
                    && let Some(char1) = self.object.chars.get(1)
                {
                    Door::new(pos).set_chars([*char0, *char1]).into_ref()
                } else {
                    return Err(PlacingError::ParameterError);
                }
            }
            EnvKind::Chest => {
                if let Some(char) = self.object.chars.get(0)
                    && let Some(inv_key) = self.object.inv
                    && let Some(inv_ref) = world_ref.generate_inventory(inv_key)
                {
                    Chest::new(
                        pos,
                        self.object.name.clone(),
                        *char,
                        self.object.colour,
                        inv_ref,
                    )
                    .into_ref()
                } else {
                    return Err(PlacingError::ParameterError);
                }
            }
        })
    }
}
