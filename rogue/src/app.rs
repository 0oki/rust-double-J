use rand::seq::IndexedRandom;
use ratatui::Frame;
use ratatui::widgets::{Block, Paragraph, List, ListItem, ListState, Tabs};
use ratatui::style::{Color, Style};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, KeyCode};
use ratatui::layout::{Constraint, Layout};
use ratatui::text::{Line, Span};
use crate::map::{generate_map, Tile};
use crate::dungeon::{DungeonLevel, LevelConfig};
use crate::app_state::{Screen, PauseMenuState, PauseTab, MainMenuState};
use crate::entity::{Entity, Class};

pub struct App {
    exit: bool,
    current_level: DungeonLevel,
    screen: Screen,
    pause_menu: PauseMenuState,
    main_menu: MainMenuState,
    player: Entity,
    //game: Option<Game>,
}

impl App {

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        while !self.exit {
        terminal.draw(|frame| self.draw(frame))?;
        if let Some(key) = event::read()?.as_key_press_event() {
            self.handle_key(key.code);
        }
        }
        Ok(())
    }

    pub fn new() -> Self {

        let level = LevelConfig{
            sector_width: 10, 
            sector_height: 6,
            min_cols: 2,
            max_cols: 3,
            min_rows: 1,
            max_rows: 2,
            extra_count: 3,
        };

        let map = generate_map(&level);

        let (player_x, player_y) = map.random_room_floor_position().expect("Pas de salle sur la carte.");

        let player = Entity::new(
            player_x,
            player_y,
            20, // Santé maximale
            0,  // Défense
            1,  // Dégâts
            Class::Player,
            String::from("Héros"),
            1,  // Niveau
            true,
            false,
        );

        let mut dungeon = DungeonLevel{
            floor: 0,
            map: map,
            entities: Vec::new(),
        };

        // Entité test
        let mut rng = rand::rng();
        let available: Vec<(usize, usize)> = dungeon.map.available_floor_positions()
            .into_iter().filter(|&(x, y)| (x, y) != player.position() && dungeon.entity_at(x, y).is_none())
            .collect();
        let indices: Vec<usize> = (0..available.len()).collect();
        let choice: Vec<usize> = indices.sample(&mut rng, 2).copied().collect();

        for i in &choice {
            let (x, y) = available[*i];

            let entity = match i {
                value if *value == choice[0] => Entity::new(x, y, 10, 0, 1, Class::Cockroach, "El Cock".to_string(), 1, false, true),
                value if *value == choice[1] => Entity::new(x, y, 10, 0, 1, Class::MarieChristine, "Marie".to_string(), 1, true, false),
                _ => Entity::test(x, y),
            };

            dungeon.entities.push(entity);
        }

        Self {
            screen: Screen::MainMenu,
            pause_menu: PauseMenuState::new(),
            main_menu: MainMenuState::new(),
            exit: false,
            current_level: dungeon,
            player: player,
        }

    }

    fn draw(&mut self, frame: &mut Frame) {
        match self.screen {
            Screen::MainMenu => self.draw_main_menu(frame),
            Screen::Playing => self.draw_playing(frame),
            Screen::PauseMenu => self.draw_pause_menu(frame),
            Screen::Commands => self.draw_commands(frame),
        }
    }

    // --- GESTION DES TOUCHES

    /// Gestion centrale des touches.
    fn handle_key(&mut self, code: KeyCode) {
    match self.screen {
        Screen::MainMenu => self.handle_main_menu_key(code),
        Screen::Playing => self.handle_playing_key(code),
        Screen::PauseMenu => self.handle_pause_menu_key(code),
        Screen::Commands => self.handle_commands_key(code),
        }
    }

    /// Gestion des touches depuis le menu principal.
    fn handle_main_menu_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Up => {
                self.main_menu.previous_item(4);
            }
            KeyCode::Down => {
                self.main_menu.next_item(4);
            }
            KeyCode::Enter => {
                self.activate_main_menu_selection();
            }
            KeyCode::Char('x') => {
                self.exit = true;
            }
            _ => (),
        }
    }

    /// Activation des touches sur le menu principal.
    fn activate_main_menu_selection(&mut self) {
        match self.main_menu.selected_index {
            0 => {
                self.screen = Screen::Playing
            }
            1 => {
                self.screen = Screen::Playing
            }
            2 => {
                self.screen = Screen::Commands
            }
            3 => {
                self.exit = true
            }
            _ => {}
        }
    }

    /// Gestion des touches depuis le menu pause.
    fn handle_pause_menu_key(&mut self, code: KeyCode) {
    match code {
            KeyCode::Esc => {
                self.screen = Screen::Playing;
            }
            KeyCode::Left => {
                self.pause_menu.previous_tab();
            }
            KeyCode::Right => {
                self.pause_menu.next_tab();
            }
            KeyCode::Up => {
                let item_count = self.pause_item_count();
                self.pause_menu.previous_item(item_count);
            }
            KeyCode::Down => {
                let item_count = self.pause_item_count();
                self.pause_menu.next_item(item_count);
            }
            KeyCode::Enter => {
                self.activate_pause_selection();
            }
            KeyCode::Char('x') => self.exit = true,
            _ => {}
        }   
    }

    /// Compte du nombre d'objets par page du menu pause.
    fn pause_item_count(&self) -> usize {
        match self.pause_menu.active_tab {
            PauseTab::Weapons => 0,
            PauseTab::Armor => 0,
            PauseTab::Items => 0,
            PauseTab::Options => 3,
        }
    }

    /// Fonction activant l'action du joueur selon sa sélection sur l'onglet Option du menu pause.
    fn activate_pause_selection(&mut self) {
        if self.pause_menu.active_tab == PauseTab::Options {
            match self.pause_menu.current_index() {
                0 => {
                    self.screen = Screen::Playing
                }
                1 => {

                }
                2 => {
                    self.screen = Screen::MainMenu
                }
                _ => {}
            }
        }
    }

    /// Gestion des touches depuis les commandes.
    fn handle_commands_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => self.screen = Screen::MainMenu,
            KeyCode::Char('x') => self.exit = true,
            _ => (),
        }
    }

    /// Gestion des touches en jeu.
    fn handle_playing_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => self.screen = Screen::PauseMenu,
            KeyCode::Char('x') => self.exit = true,
            KeyCode::Char('y') => {self.try_move_player(0, -1);}, // Up
            KeyCode::Char('g') => {self.try_move_player(-1, 0);}, // Left
            KeyCode::Char('h') => {self.try_move_player(0, 1);}, // Down
            KeyCode::Char('j') => {self.try_move_player(1, 0);}, // Right
            KeyCode::Char('t') => {self.try_move_player(-1, -1);}, // Up-Left
            KeyCode::Char('u') => {self.try_move_player(1, -1);}, // Up-Right
            KeyCode::Char('b') => {self.try_move_player(-1, 1);}, // Down-left
            KeyCode::Char('n') => {self.try_move_player(1, 1);}, // Down-Right
            KeyCode::Char(',') => {}, // Pick up an object
            KeyCode::Char('d') => {}, // Drop an object
            KeyCode::Char('e') => {}, // Eat 
            KeyCode::Char('q') => {}, // Quaff a potion
            KeyCode::Char('r') => {}, // Read a scroll
            KeyCode::Char('w') => {}, // Wield a weapon
            KeyCode::Char('W') => {}, // Wear an armor
            KeyCode::Char('T') => {}, // Take off an armor
            KeyCode::Char('a') => {}, // Throw an arrow
            KeyCode::Char('P') => {}, // Put on a ring
            KeyCode::Char('R') => {}, // Remove a ring
            KeyCode::Char('z') => {}, // Zap a wand
            KeyCode::Char('s') => {}, // Search for traps nearby
            KeyCode::Char('>') => {}, // Go up
            KeyCode::Char('<') => {}, // Go down
            _ => {}
        }
    }

    fn draw_playing(&self, frame: &mut Frame) {

        let map_width = self.current_level.map.width() as u16 + 2;
        let map_height = self.current_level.map.height() as u16 + 2;

        // Draws the default screen if state equals 0.
        let [header, body, footer] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(4),
        ]).areas(frame.area());

        let [_, map_area, _] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(map_height),
            Constraint::Fill(1),
        ]).areas(body);

        let [_, centered_map, _] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Length(map_width),
            Constraint::Fill(1),
        ]).areas(map_area);

        frame.render_widget(Block::bordered(), header);

        
        let paragraph = Paragraph::new(self.render_map(&self.current_level.entities))
            .block(Block::bordered().title("Map"));
        frame.render_widget(paragraph, centered_map);

        frame.render_widget(Block::bordered().title("Status. Press x to exit."), footer);
    }

    fn draw_commands(&self, frame: &mut Frame) {
        frame.render_widget(Block::bordered().title("commands"), frame.area());
    }

    /// Fonction traçant le menu pause.
    fn draw_pause_menu(&self, frame: &mut Frame) {
        let titles = ["Armes", "Armures", "Objets", "Options"];

        // Pour laisser de l'espace sur les côtés
        let [_left_space, menu_space, _right_space] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Fill(4),
            Constraint::Fill(1),
        ]).areas(frame.area());

        // Organisation verticale en trois parties
        let [header, body, footer] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Fill(3),
            Constraint::Fill(1),
        ]).areas(menu_space);

        // Rendu des onglets
        let tabs = Tabs::new(titles)
            .select(self.pause_menu.active_tab.index())
            .block(Block::bordered().title("Pause"))
            .highlight_style(Style::new().fg(Color::Yellow).bold());
        
        frame.render_widget(tabs, header);

        // Rendu de la partie centrale
        match self.pause_menu.active_tab {
            PauseTab::Options => {
                let options = vec![
                    ListItem::new("Reprendre"),
                    ListItem::new("Sauvegarder"),
                    ListItem::new("Menu principal")
                ];

                let mut list_state = ListState::default();
                list_state.select(Some(self.pause_menu.current_index()));

                let list = List::new(options)
                    .block(Block::bordered().title("Options"))
                    .highlight_style(Style::new().fg(Color::LightCyan).bold())
                    .highlight_symbol("> ");

                frame.render_stateful_widget(list, body, &mut list_state);
            }

            PauseTab::Weapons => {
                let paragraph = Paragraph::new("Inventaire des armes")
                    .block(Block::bordered().title("Armes"));
                frame.render_widget(paragraph, body);
            }

            PauseTab::Armor => {
                let paragraph = Paragraph::new("Inventaire des armures")
                    .block(Block::bordered().title("Armures"));
                frame.render_widget(paragraph, body);
            }

            PauseTab::Items => {
                let paragraph = Paragraph::new("Inventaire des objets")
                    .block(Block::bordered().title("Objets"));
                frame.render_widget(paragraph, body);
            }
        }

        // Rendu des instructions
        let instructions = Paragraph::new(
            "Gauche / Droite : onglets | Échap : reprendre"
        );

        frame.render_widget(instructions, footer);


    }

    fn draw_main_menu(&self, frame: &mut Frame) {
        let options = vec![
            ListItem::new("Nouvelle partie"),
            ListItem::new("Reprendre"),
            ListItem::new("Commandes"),
            ListItem::new("Quitter"),
        ];

        let mut list_state = ListState::default();
        list_state.select(Some(self.main_menu.selected_index));

        let list = List::new(options)
            .block(Block::bordered().title("Rogue"))
            .highlight_style(Style::new().fg(Color::LightCyan).bold())
            .highlight_symbol("> ");

        let [_, center, _] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Fill(4),
            Constraint::Fill(1),
        ]).areas(frame.area());

        let [_, menu_area, _] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Fill(4),
            Constraint::Fill(1),
        ]).areas(center);

        frame.render_stateful_widget(list, menu_area, &mut list_state);
    }

    fn try_move_player(&mut self, dx: isize, dy: isize) -> bool {
        let current_x = self.player.x();
        let current_y = self.player.y();

        let destination = self.current_level.map.step(
            current_x, 
            current_y, 
            dx, 
            dy
        );

        match destination {
            Some((x, y)) => {

                if let Some(entity) = self.current_level.entity_at_mut(x, y) {

                    if entity.is_friendly() {
                        return false;
                    }

                    self.player.attack(entity);
                    self.current_level.entities.retain(|entity| entity.alive());
                    return true

                }

                self.player.set_x(x); 
                self.player.set_y(y);
                true
            }
            None => false,
        }

    }

    fn render_map(&self, entities: &[Entity]) -> Vec<Line<'static>> {
        let mut result: Vec<Line<'static>> = Vec::new();
        let player_position = (self.player.x(), self.player.y());
        let player_style = Style::new().fg(Color::LightGreen).bold();
        let enemy_style = Style::new().fg(Color::Red).bold();
        let npc_style = Style::new().fg(Color::Cyan).bold();
        let _object_style = Style::new().fg(Color::Yellow).bold();
        let stair_style = Style::new().fg(Color::Magenta).bold();


        for (y, row) in self.current_level.map.tiles().iter().enumerate() {
            let mut line: Vec<Span<'static>> = Vec::new();

            for (x, tile) in row.iter().enumerate() {

                let mut is_entity = false;

                if (x, y) == player_position {
                    line.push(Span::styled("@", player_style));
                    continue;
                }

                for entity in entities {
                    let entity_position = (entity.x(), entity.y());
                    let style = if !entity.is_friendly() {
                        enemy_style
                    } else {
                        npc_style
                    };

                    if (x, y) == entity_position {
                        line.push(Span::styled(entity.class().glyph().to_string(), style));
                        is_entity = true;
                        break;
                    }

                }

                if !is_entity {
                    let style = if *tile == Tile::StairCase {
                        stair_style
                    } else {
                        Style::new()
                    };
                    
                    line.push(Span::styled(tile.to_char().to_string(), style));
                }
                    
                } 
            
            result.push(Line::from(line));
        }

        result
    }

}