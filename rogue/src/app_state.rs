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
    pub weapon_index: usize,
    pub armor_index: usize,
    pub item_index: usize,
    pub option_index: usize,
}

impl PauseMenuState {

    pub fn new() -> Self {
        Self {
            active_tab: PauseTab::Weapons,
            weapon_index: 0,
            armor_index: 0,
            item_index: 0,
            option_index: 0,
        }
    }

    pub fn next_tab(&mut self) {
        self.active_tab = self.active_tab.next();
    }

    pub fn previous_tab(&mut self) {
        self.active_tab = self.active_tab.previous();
    }

    pub fn next_item(&mut self, item_count: usize) {

        let index = self.current_index_mut();

        if item_count == 0 {
            *index = 0;
            return;
        }

        *index = (*index % item_count + 1) % item_count;
    }

    pub fn previous_item(&mut self, item_count: usize) {

        let index = self.current_index_mut();

        if item_count == 0 {
            *index = 0;
            return;
        }

        let current = *index % item_count;

        *index = if current == 0 {
            item_count - 1
        } else {
            *index - 1
        };

    }

    pub fn current_index_mut(&mut self) -> &mut usize {
        match self.active_tab {
            PauseTab::Weapons => {
                &mut self.weapon_index
            }
            PauseTab::Armor => {
                &mut self.armor_index
            }
            PauseTab::Items => {
                &mut self.item_index
            }
            PauseTab::Options => {
                &mut self.option_index
            }
        }
    }

    pub fn current_index(&self) -> usize {
        match self.active_tab {
            PauseTab::Weapons => {
                self.weapon_index
            }
            PauseTab::Armor => {
                self.armor_index
            }
            PauseTab::Items => {
                self.item_index
            }
            PauseTab::Options => {
                self.option_index
            }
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
        assert_eq!(state.current_index(), 1);

        state.next_item(3);
        state.next_item(3);
        assert_eq!(state.current_index(), 0);

        state.previous_item(3);
        assert_eq!(state.current_index(), 2);

        state.previous_item(0);
        assert_eq!(state.current_index(), 0);
    }

    #[test]
    fn test_independent_tab_indices() {
        let mut state = PauseMenuState::new();

        // On sélectionne le troisième élément des armes.
        state.next_item(3);
        state.next_item(3);

        assert_eq!(state.current_index(), 2);

        // On passe aux armures.
        state.next_tab();
        assert_eq!(state.current_index(), 0);

        // On avance dans les armures.
        state.next_item(4);
        assert_eq!(state.current_index(), 1);

        // On revient aux armes : l'index est conservé.
        state.previous_tab();
        assert_eq!(state.current_index(), 2);
    }

}