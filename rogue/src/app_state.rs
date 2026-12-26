#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// `enum` permettant d'identifier les différents états de jeu.
pub enum Screen {
    MainMenu,
    Playing,
    PauseMenu,
    Commands,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// `enum` permettant d'identifier les différents onglets du menu pause.
pub enum PauseTab {
    Weapons,
    Armor,
    Items,
    Options,
}

impl PauseTab {

    pub fn next(&self) -> Self {
        match self {
            Self::Weapons => Self::Armor,
            Self::Armor => Self::Items,
            Self::Items => Self::Options,
            Self::Options => Self::Weapons,
        }
    }

    pub fn previous(&self) -> Self {
        match self {
            Self::Weapons => Self::Options,
            Self::Armor => Self::Weapons,
            Self::Items => Self::Armor,
            Self::Options => Self::Items,
        }
    }

    pub fn index(&self) -> usize {
        match self {
            Self::Weapons => 0,
            Self::Armor => 1,
            Self::Items => 2,
            Self::Options => 3,
        }
    }
}

#[derive(Debug, Clone)]
// `struct` permettant de garder en mémoire la dernière position dans le menu pause.
pub struct PauseMenuState {
    pub active_tab: PauseTab,
    pub selected_index: usize,
}

impl PauseMenuState {

    pub fn new() -> Self {
        Self {
            active_tab: PauseTab::Weapons,
            selected_index: 0,
        }
    }

    pub fn next_tab(&mut self) {
        self.active_tab = self.active_tab.next();
        self.selected_index = 0;
    }

    pub fn previous_tab(&mut self) {
        self.active_tab = self.active_tab.previous();
        self.selected_index = 0;
    }

    pub fn next_item(&mut self, item_count: usize) {

        if item_count == 0 {
            self.selected_index = 0;
            return;
        }

        self.selected_index = (self.selected_index + 1) % item_count;
    }

    pub fn previous_item(&mut self, item_count: usize) {

        if item_count == 0 {
            self.selected_index = 0;
            return;
        }

        if self.selected_index == 0 {
            self.selected_index = item_count - 1;
        } else {
            self.selected_index -= 1;
        }

    }
}

#[derive(Debug, Clone)]
pub struct MainMenuState {
    pub selected_index: usize
}

impl MainMenuState {

    pub fn new() -> Self {
        Self {
            selected_index: 0
        }
    }

    pub fn next_item(&mut self, item_count: usize) {

        if item_count == 0 {
            self.selected_index = 0;
            return;
        }

        self.selected_index = (self.selected_index + 1) % item_count;
    }

    pub fn previous_item(&mut self, item_count: usize) {

        if item_count == 0 {
            self.selected_index = 0;
            return;
        }

        if self.selected_index == 0 {
            self.selected_index = item_count - 1;
        } else {
            self.selected_index -= 1;
        }

    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pause_tab_navigation() {
        let mut state = PauseMenuState::new();

        assert_eq!(state.active_tab, PauseTab::Weapons);

        state.next_tab();
        assert_eq!(state.active_tab, PauseTab::Armor);

        state.next_tab();
        assert_eq!(state.active_tab, PauseTab::Items);

        state.next_tab();
        assert_eq!(state.active_tab, PauseTab::Options);

        state.next_tab();
        assert_eq!(state.active_tab, PauseTab::Weapons);

        state.previous_tab();
        assert_eq!(state.active_tab, PauseTab::Options);
    }

    #[test]
    fn test_item_navigation() {
        let mut state = PauseMenuState::new();

        state.next_item(3);
        assert_eq!(state.selected_index, 1);

        state.next_item(3);
        state.next_item(3);
        assert_eq!(state.selected_index, 0);

        state.previous_item(3);
        assert_eq!(state.selected_index, 2);

        state.previous_item(0);
        assert_eq!(state.selected_index, 0);
    }

}