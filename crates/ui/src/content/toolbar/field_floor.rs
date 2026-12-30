use super::{FIELD_MIN_WIDTH, NewTabTrail, shows_incognito_badge};
use crate::window::chrome::Chrome;

const INCOGNITO_BADGE_MIN_WIDTH: f32 = 110.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolbarFieldFloor {
    Address,
    IncognitoBadge,
    None,
}

impl ToolbarFieldFloor {
    pub(super) fn width(self) -> f32 {
        match self {
            ToolbarFieldFloor::Address => FIELD_MIN_WIDTH,
            ToolbarFieldFloor::IncognitoBadge => INCOGNITO_BADGE_MIN_WIDTH,
            ToolbarFieldFloor::None => 0.0,
        }
    }

    pub(super) fn reserved(self, trail: NewTabTrail, minimum: f32) -> (f32, usize) {
        match self {
            ToolbarFieldFloor::Address => trail.reserved_field(minimum),
            ToolbarFieldFloor::IncognitoBadge => (self.width(), 1),
            ToolbarFieldFloor::None => (self.width(), 0),
        }
    }

    pub(crate) fn of(c: &Chrome, owns_incognito: bool) -> ToolbarFieldFloor {
        if !c.state.compact_address_in(c.window.id.as_str()) {
            ToolbarFieldFloor::Address
        } else if shows_incognito_badge(c, owns_incognito) {
            ToolbarFieldFloor::IncognitoBadge
        } else {
            ToolbarFieldFloor::None
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolbarField {
    pub floor: ToolbarFieldFloor,
    pub trail: NewTabTrail,
}

impl From<NewTabTrail> for ToolbarField {
    fn from(trail: NewTabTrail) -> ToolbarField {
        ToolbarField {
            floor: ToolbarFieldFloor::Address,
            trail,
        }
    }
}

impl From<ToolbarFieldFloor> for ToolbarField {
    fn from(floor: ToolbarFieldFloor) -> ToolbarField {
        ToolbarField {
            floor,
            trail: NewTabTrail::default(),
        }
    }
}
