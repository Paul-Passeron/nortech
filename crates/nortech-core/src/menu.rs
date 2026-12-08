use serde::{Deserialize, Serialize};

use crate::items::ItemStack;

/// Handed out by the server when it sends `OpenMenu`, and echoed back in
/// `MenuClick` / `CloseMenu` so that a click meant for a menu that was closed
/// meanwhile can be told apart and dropped.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Default,
    Serialize,
    Deserialize,
)]
pub struct MenuId(pub u32);

impl MenuId {
    /// The id following this one.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

/// What the client should draw for a menu: a snapshot, not a handle. The
/// server sends a whole new one whenever it changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MenuView {
    pub title: String,
    /// Laid out top to bottom.
    pub elements: Vec<MenuElement>,
}

// Indicative, can grow later, maybe with some dynamic elements
// later, implementable in the client side
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MenuElement {
    /// A grid of slots. Clicks on it are addressed with a `SlotRef`.
    Slots {
        colums: u8,
        first: u16,
        stacks: Vec<Option<ItemStack>>,
    },
    Progress {
        value: u16,
        max: u16,
        kind: ProgressKind,
    },
    Label(String),
    /// Elements laid out left to right.
    Row(Vec<Self>),

    /// Elements laid top to bottom, as a single row element
    Col(Vec<Self>),
}

// Indicative too, this can grow as well
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProgressKind {
    Arrow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SlotRef {
    Menu(u16),
    Player(u16),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ClickButton {
    Primary,
    Secondary,
}
