#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WindowDimensions {
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Tab {
    #[default]
    Home,
    System,
    Assistant,
    Tools,
}

impl Tab {
    pub const ALL: [Self; 4] = [Self::Home, Self::System, Self::Assistant, Self::Tools];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Home => "HOME",
            Self::System => "SYSTEM",
            Self::Assistant => "AI AGENT",
            Self::Tools => "TOOLS",
        }
    }

    pub const fn from_index(index: usize) -> Self {
        match index {
            0 => Self::Home,
            1 => Self::System,
            2 => Self::Assistant,
            _ => Self::Tools,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_indices_are_stable() {
        assert_eq!(Tab::from_index(0), Tab::Home);
        assert_eq!(Tab::from_index(1), Tab::System);
        assert_eq!(Tab::from_index(2), Tab::Assistant);
        assert_eq!(Tab::from_index(3), Tab::Tools);
        assert_eq!(Tab::Tools.label(), "TOOLS");
    }
}
