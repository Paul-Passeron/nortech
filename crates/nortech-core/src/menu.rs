use crate::items::ItemStack;

pub struct MenuView {
    pub title: String,
    /// laid out top to bototom
    pub elements: Vec<MenuElement>,
}

// Indicative, can grow later, maybe with some dynamic elements
// later, implementable in the client side
pub enum MenuElement {
    Slots { colums: u8, stacks: Vec<Option<ItemStack>> },
    Progress { value: u16, max: u16, kind: ProgressKind },
    Label(String),
    Row(Vec<MenuElement>),
}

// Indicative too, this can grow as well
pub enum ProgressKind {
    Arrow,
}
