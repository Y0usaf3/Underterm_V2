use crate::underterm::fonts::Scenario;
use crate::underterm::fonts::StyledText;
use crate::underterm::save::Save;
use crate::underterm::text::*;
use crate::underterm::worlds_widget::World;
use crossterm::event::KeyEvent;
use crossterm::event::KeyModifiers;
use rael::Color;
use rael::ImageAsset;
use rael::Rael;
use tokio::time::sleep;
use tokio::time::Duration;

use crate::assets;
use crate::underterm::text::TextCommand;
use assets::*;

mod fonts;

mod figlet;
mod new;
mod save;
mod text;
mod worlds_widget;

pub use crate::underterm::new::new;

pub enum Map {
    Intro,
    Menu,
    Exit,
    New,
}

struct IntroScene {
    text: Vec<TextCommand>,
    image: Option<ImageAsset<120, 66>>,
}

pub async fn check_if_we_should_exit_aah(rael: &Rael) -> bool {
    rael.inputs.snapshot().await.keys.contains(&KeyEvent::new(
        crossterm::event::KeyCode::Enter,
        KeyModifiers::NONE,
    ))
}

pub async fn introduction(rael: &mut Rael) -> Map {
    let center_w = (rael.widht / 2) - 60;
    let intro_scenes: [IntroScene; 9] = [
        IntroScene {
            image: Some(INTRO_1),
            text: vec![
                TextCommand::Text("Long ago, two races ruled over Earth: ".into()),
                TextCommand::ColoredText("HUMANS ".into(), Color::new(255, 255, 100)),
                TextCommand::Text("and ".into()),
                TextCommand::ColoredText(
                    "MONSTERS. and mraow mrp mrp".into(),
                    Color::new(255, 255, 100),
                ),
            ],
        },
        IntroScene {
            image: Some(INTRO_2),
            text: vec![TextCommand::Text(
                "One day, war broke out between the two races.".into(),
            )],
        },
        IntroScene {
            image: Some(INTRO_3),
            text: vec![TextCommand::Text(
                "After a long battle, the humans were victorious.".into(),
            )],
        },
        IntroScene {
            image: Some(INTRO_3),
            text: vec![TextCommand::Text(
                "They sealed the monsters underground with a magic spell.".into(),
            )],
        },
        IntroScene {
            image: None,
            text: vec![
                TextCommand::Delay(Duration::from_millis(500)),
                TextCommand::Text("Many years later...".into()),
            ],
        },
        IntroScene {
            image: Some(INTRO_4),
            text: vec![
                TextCommand::ColoredText("MT. EBOTT".into(), Color::new(255, 255, 0)),
                TextCommand::Delay(Duration::from_millis(300)),
                TextCommand::Text(" | 201X".into()), // magic trick
            ],
        },
        IntroScene {
            image: Some(INTRO_4),
            text: vec![TextCommand::Text(
                "Legends say that those who climb the mountain never return.".into(),
            )],
        },
        IntroScene {
            image: Some(INTRO_5),
            text: vec![
                TextCommand::ColoredText("M".to_string(), Color::new(0, 0, 0)),
                TextCommand::Delay(Duration::from_secs(2)),
            ],
        },
        IntroScene {
            image: Some(INTRO_6),
            text: vec![
                TextCommand::ColoredText("M".to_string(), Color::new(0, 0, 0)),
                TextCommand::Delay(Duration::from_secs(2)),
            ],
        },
    ];
    let mut should_exit = false;
    let mut current_scene = vec![StyledText {
        content: "mraow".to_string(),
        fg: Color::new(255, 255, 255),
    }];
    for (i, scene) in intro_scenes.iter().enumerate() {
        if !should_exit {
            should_exit = check_if_we_should_exit_aah(rael).await;
        }
        let mut scenario = Scenario::new(
            Color::new(0, 0, 0),
            (0, (rael.height as usize / 2) + 27, 0),
            Some((true, i == 4)),
            "./src/underterm/default.flf",
            120,
        );

        let mut writer = TextWriter::new(&scene.text);

        while !should_exit {
            match writer.next_step() {
                WriterResult::Render(segments) => {
                    if !should_exit {
                        should_exit = check_if_we_should_exit_aah(rael).await;
                    }
                    current_scene = segments.clone();
                    rael.clear();

                    if let Some(img) = scene.image {
                        rael.set_image(img, (center_w as usize, 1, 0));
                    }

                    scenario.set_text(rael, &segments);

                    let _ = rael.render(None).await;
                    tokio::select! {
                        _ = tokio::time::sleep(Duration::from_millis(40)) => {},
                        _ = async {
                            loop {
                                if rael.inputs.take_snapshot().await.keys.contains(&KeyEvent::new(
                                    crossterm::event::KeyCode::Enter,
                                    KeyModifiers::NONE,
                                )) {
                                    break;
                                }
                                tokio::task::yield_now().await;
                                sleep(Duration::from_millis(2)).await;
                            }
                        } => {
                            should_exit = true;
                        }
                    };
                }
                WriterResult::Wait(dur) => {
                    tokio::select! {
                        _ = tokio::time::sleep(dur) => {},
                        _ = async {
                            loop {
                                if check_if_we_should_exit_aah(rael).await {
                                    break;
                                }
                                tokio::task::yield_now().await;
                            }
                        } => {
                            should_exit = true;
                        }
                    };
                }
                WriterResult::Finished => break,
            }
        }
        if should_exit {
            let mut ii: f32 = 1.0;
            for _ in 0..20 {
                rael.force_clear();
                if let Some(img) = scene.image {
                    rael.set_image(img, (center_w as usize, 1, 0));
                }
                scenario.set_text(rael, &current_scene);
                let _ = rael.render(Some(ii)).await;
                ii -= 0.1;
                sleep(Duration::from_millis(30)).await;
            }
            rael.force_clear();
            return Map::Menu;
        } else {
            sleep(Duration::from_secs(1)).await;
        }
    }

    rael.force_clear();
    let _ = rael.render(None).await;
    Map::Menu
}

#[derive(Debug, Clone, PartialEq)]
pub enum MapPage {
    Main,
    Settings,
    Worlds,
    Credits,
}

#[derive(Debug, Clone)]
pub struct Buttons {
    btns: Vec<Button>,
    current: u8,
    selected_color: Color,
    unselected_color: Color,
}

#[derive(Debug, Clone)]
pub struct Button {
    text: String,
    action: MapPage,
}

#[derive(PartialEq)]
enum State {
    Up,
    Down,
    Left,
    Right,
    Enter,
}

impl Buttons {
    pub fn new(btns: Vec<Button>, scolor: Color, ucolor: Color) -> Self {
        Buttons {
            btns,
            current: 0,
            selected_color: scolor,
            unselected_color: ucolor,
        }
    }

    pub fn get_btns_text(&self) -> Vec<StyledText> {
        let mut temp = Vec::new();
        for (i, btn) in self.btns.iter().enumerate() {
            temp.push(StyledText {
                content: btn.text.to_owned(),
                fg: if i as u8 == self.current {
                    self.selected_color
                } else {
                    self.unselected_color
                },
            });
        }
        temp
    }

    pub fn up(&mut self) -> Vec<StyledText> {
        if self.current == 0 {
            self.current = self.btns.len() as u8 - 1;
        } else {
            self.current -= 1;
        };
        self.get_btns_text()
    }

    pub fn down(&mut self) -> Vec<StyledText> {
        self.current = (self.current + 1) % self.btns.len() as u8;
        self.get_btns_text()
    }

    pub fn enter(&self) -> MapPage {
        self.btns[self.current as usize].action.clone()
    }
}

pub async fn menu(rael: &mut Rael) -> Map {
    rael.force_clear();
    let mut page = MapPage::Main;
    let world = if Save::save_exist() {
        let save = Save::load();
        if let Ok(save) = save {
            Some(World {
                name: Some(save.name),
                map_name: Some(save.map_path),
                level_of_violence: Some(save.lvl.to_string()),
                time: Some(save.time),
            })
        } else {
            None
        }
    } else {
        None
    };

    // Initialize the Buttons controller
    let mut main_buttons = Buttons::new(
        vec![
            Button {
                text: "New".to_string(),
                action: MapPage::Worlds,
            },
            Button {
                text: "Settings".to_string(),
                action: MapPage::Settings,
            },
            Button {
                text: "Credits".to_string(),
                action: MapPage::Credits,
            },
        ],
        Color::new(255, 255, 100),
        Color::new(255, 255, 255),
    );

    let mut world_buttons = Buttons::new(
        vec![
            Button {
                text: "Continue".to_string(),
                action: MapPage::Worlds,
            },
            Button {
                text: "Reset".to_string(),
                action: MapPage::Settings,
            },
            Button {
                text: "Settings".to_string(),
                action: MapPage::Credits,
            },
        ],
        Color::new(255, 255, 100),
        Color::new(255, 255, 255),
    );

    let mut s = Scenario::new(
        Color::new(0, 0, 0),
        (0, 0, 1),
        Some((true, false)),
        "./src/underterm/term.flf",
        40,
    );
    let mut active_exit = false;

    loop {
        match &page {
            MapPage::Main => {
                rael.clear();
                let mut state: Option<State> = None;

                let styled_btns = main_buttons.get_btns_text();

                for (i, styled_text) in styled_btns.iter().enumerate() {
                    s.y = (i as u16 * 18).into();
                    s.set_text(rael, &vec![styled_text.clone()]);
                }

                let _ = rael.render(None).await;

                if active_exit {
                    let mut z = 1.0;
                    for _ in 0..20 {
                        rael.force_clear();
                        z += 0.1;
                        let styled_btns = main_buttons.get_btns_text();

                        for (i, styled_text) in styled_btns.iter().enumerate() {
                            s.y = (i as u16 * 18).into();
                            s.set_text(rael, &vec![styled_text.clone()]);
                        }

                        let _ = rael.render(Some(z)).await;
                        sleep(Duration::from_millis(30)).await;
                    }
                    rael.force_clear();
                    page = MapPage::Worlds;
                } else {
                    tokio::select! {
                        _ = async {
                            loop {
                                let snapshot = rael.inputs.take_snapshot().await;

                                if snapshot.keys.contains(&KeyEvent::new(crossterm::event::KeyCode::Up, KeyModifiers::NONE)) {
                                     state = Some(State::Up);
                                    break;
                                }

                                if snapshot.keys.contains(&KeyEvent::new(crossterm::event::KeyCode::Down, KeyModifiers::NONE)) {
                                    state = Some(State::Down);
                                    break;
                                }

                                if snapshot.keys.contains(&KeyEvent::new(crossterm::event::KeyCode::Enter, KeyModifiers::NONE)) {
                                    state = Some(State::Enter);
                                    break;
                                };

                                sleep(Duration::from_millis(8)).await;
                            }
                        } => {
                            if state == Some(State::Up) {
                                main_buttons.up();
                            } else if state == Some(State::Down) {
                                main_buttons.down();
                            } else if state == Some(State::Enter) {
                                if main_buttons.enter() == MapPage::Worlds {
                                   active_exit = true;
                                } else {
                                    page = main_buttons.enter()
                                }
                            }
                        }
                    };
                }
            }
            MapPage::Settings => return Map::Exit,
            MapPage::Worlds => {
                rael.force_clear();
                if let Some(world) = &world {
                    let texts = world_buttons.get_btns_text();
                    world.draw_world(rael, 10, texts);
                    let _ = rael.render(None).await;
                } else {
                    return Map::New;
                }
                let mut state: Option<State> = None;
                tokio::select! {
                    _ = async {
                        loop {
                            let snapshot = rael.inputs.take_snapshot().await;

                            if snapshot.keys.contains(&KeyEvent::new(crossterm::event::KeyCode::Up, KeyModifiers::NONE)) {
                                 state = Some(State::Up);
                                break;
                            }

                            if snapshot.keys.contains(&KeyEvent::new(crossterm::event::KeyCode::Down, KeyModifiers::NONE)) {
                                state = Some(State::Down);
                                break;
                            }

                            if snapshot.keys.contains(&KeyEvent::new(crossterm::event::KeyCode::Left, KeyModifiers::NONE)) {
                                 state = Some(State::Left);
                                break;
                            }

                            if snapshot.keys.contains(&KeyEvent::new(crossterm::event::KeyCode::Right, KeyModifiers::NONE)) {
                                state = Some(State::Right);
                                break;
                            }

                            if snapshot.keys.contains(&KeyEvent::new(crossterm::event::KeyCode::Enter, KeyModifiers::NONE)) {
                                state = Some(State::Enter);
                                break;
                            };

                            sleep(Duration::from_millis(8)).await;
                        }
                    } => {
                        if state == Some(State::Up) || state == Some(State::Left){
                            world_buttons.up();
                        } else if state == Some(State::Down) || state == Some(State::Right) {
                            world_buttons.down();
                        } else if state == Some(State::Enter) {
                            page = world_buttons.enter();
                        }
                    }
                };
            }
            MapPage::Credits => {
                return Map::Exit;
            }
        }
    }
}

// ok so uh, gotta work on the Worlds map, i uh, need to start working on the save file stuff
