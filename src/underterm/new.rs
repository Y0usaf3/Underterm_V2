use crate::underterm::Map;
use crossterm::event::KeyEvent;
use crossterm::event::KeyModifiers;
use tokio::time::sleep;
use tokio::time::Duration;

use rael::Color;

use crate::underterm;
use crate::underterm::fonts::{Scenario, StyledText};
use crate::Rael;

#[derive(PartialEq)]
pub enum IsSelected {
    Char(char),
    Quit,
    Backspace,
    Done,
}

pub async fn new(rael: &mut Rael) -> underterm::Map {
    rael.force_clear();
    let mut current_btn = IsSelected::Char('A');
    let mut scenario = Scenario::new(
        Color::new(0, 0, 0),
        (0, 2, 1),
        Some((true, false)),
        "./src/underterm/default.flf",
        1000,
    );
    let mut current_idx = 0;
    let columns = 7;
    let cell_w = 14;
    let cell_h = 8;
    let total_cells = 55;
    let total_grid_w = columns * cell_w;
    let total_grid_h = 9 * cell_h;
    let margin_x = ((rael.widht as usize - total_grid_w) / 2) + 5;
    let margin_y = ((rael.height as usize - total_grid_h) / 2) + 8;
    let mut name: String = "".to_string();
    let mut exit = false;

    loop {
        if exit {
            rael.force_clear();
            let _ = rael.render(None).await;
            return Map::Menu;
        }
        scenario.y = 2;
        scenario.is_centered_x = true;

        scenario.set_text(
            rael,
            &vec![StyledText {
                content: "Name the fallen human".to_string(),
                fg: Color::new(255, 255, 255),
            }],
        );
        scenario.y = 10;
        if !name.is_empty() {
            scenario.set_text(
                rael,
                &vec![StyledText {
                    content: name.clone(),
                    fg: Color::new(255, 255, 255),
                }],
            );
        }
        scenario.is_centered_x = false;

        for i in 0..total_cells + 1 {
            let col = i % columns;
            let row = i / columns;
            if i < 52 {
                scenario.x = col * cell_w + margin_x;
                scenario.y = row * cell_h + margin_y;

                let char = (if i < 26 {
                    b'A' + (i % 26) as u8
                } else {
                    b'a' + (i % 26) as u8
                } as char);

                scenario.set_text(
                    rael,
                    &vec![StyledText {
                        content: char.to_string(),
                        fg: (if let IsSelected::Char(v) = current_btn
                            && v == char
                        {
                            Color::new(255, 255, 100)
                        } else {
                            Color::new(255, 255, 255)
                        }),
                    }],
                );
            } else {
                match i {
                    53 => {
                        scenario.y = (row + 1) * cell_h + margin_y;
                        scenario.x = margin_x;
                        scenario.set_text(
                            rael,
                            &vec![StyledText {
                                content: "Quit".to_string(),
                                fg: if IsSelected::Quit == current_btn {
                                    Color::new(255, 255, 100)
                                } else {
                                    Color::new(255, 255, 255)
                                },
                            }],
                        );
                    }
                    54 => {
                        scenario.is_centered_x = true;
                        scenario.set_text(
                            rael,
                            &vec![StyledText {
                                content: "Backspace".to_string(),
                                fg: if IsSelected::Backspace == current_btn {
                                    Color::new(255, 255, 100)
                                } else {
                                    Color::new(255, 255, 255)
                                },
                            }],
                        );
                        scenario.is_centered_x = false;
                    }
                    55 => {
                        scenario.x = (6 * cell_w) + margin_x + 3
                            - scenario.figlet.get_char_widths("Done") as usize;
                        scenario.set_text(
                            rael,
                            &vec![StyledText {
                                content: "Done".to_string(),
                                fg: if IsSelected::Done == current_btn {
                                    Color::new(255, 255, 100)
                                } else {
                                    Color::new(255, 255, 255)
                                },
                            }],
                        );
                    }
                    _ => {}
                }
            }
        }

        let _ = rael.render(None).await;
        rael.clear();
        tokio::select! {
                                _ = async {
                                    loop {
                                        let snapshot = rael.inputs.take_snapshot().await;

                                        if  snapshot.keys.contains(&KeyEvent::new(crossterm::event::KeyCode::Up, KeyModifiers::NONE)) {
                                                                    if current_idx >= columns {
                            current_idx -= columns;
                        }
                        else {
                            current_idx = 53; // Jump to Backspace
                        }
                                           break;
                                        }

                                        if snapshot.keys.contains(&KeyEvent::new(crossterm::event::KeyCode::Down, KeyModifiers::NONE)) {
                                                                   if current_idx + columns < total_cells {
                        current_idx += columns;
                    } else if current_idx < 52 {
                        // If we are on the last row of letters, jump to the nearest button
                        current_idx = match current_idx % columns {
                            0..=2 => 52, // Quit
                            3..=4 => 53, // Backspace
                            _ => 54,     // Done
                        };
                    }

                                           break;
                                        }

                                        if  snapshot.keys.contains(&KeyEvent::new(crossterm::event::KeyCode::Left, KeyModifiers::NONE)) {
                                                                    if current_idx > 0 {
                    current_idx -= 1;
                } else {
                    current_idx = total_cells - 1; // Wrap to 'Done'
                }

                                           break;
                                        }

                                        if  snapshot.keys.contains(&KeyEvent::new(crossterm::event::KeyCode::Right, KeyModifiers::NONE)) {
                                                                    if current_idx < total_cells - 1 {
                    current_idx += 1;
                } else {
                    current_idx = 0; // Wrap to 'A'
                }

                                           break;
                                        }

                                        if  snapshot.keys.contains(&KeyEvent::new(crossterm::event::KeyCode::Enter, KeyModifiers::NONE)) {
                                            if let IsSelected::Char(v) = current_btn {
                                            name.push(v);}
                                            if current_btn == IsSelected::Backspace && !name.is_empty()  {
                                                    name.pop();

                                            } else if current_btn == IsSelected::Quit {
                                               exit = true;
                                            }
                                            break;
                                        };

                                        sleep(Duration::from_millis(8)).await;
                                    }
                                } => {current_btn = match current_idx {
            0..=25 => IsSelected::Char((b'A' + current_idx as u8) as char),
            26..=51 => IsSelected::Char((b'a' + (current_idx - 26) as u8) as char),
            52 => IsSelected::Quit,
            53 => IsSelected::Backspace,
            _ => IsSelected::Done,
        };}
                            };
    }
}
