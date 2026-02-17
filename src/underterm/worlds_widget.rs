use rael::{Color, Rael};

use crate::underterm::{
    figlet::FIGfont,
    fonts::{Scenario, StyledText},
};

pub struct World {
    pub name: Option<String>,
    pub level_of_violence: Option<String>,
    pub time: Option<String>,
    pub map_name: Option<String>,
}

impl World {
    pub fn draw_world(&self, rael: &mut Rael, y: u16, texts: Vec<StyledText>) {
        if let Some(name) = &self.name
            && let Some(level_of_violence) = &self.level_of_violence
            && let Some(time) = &self.time
            && let Some(map_name) = &self.map_name
        {
            let mut scenario = Scenario::new(
                Color::new(0, 0, 0),
                (0, y.into(), 5),
                None,
                "./src/underterm/term.flf",
                rael.widht,
            );
            //let widht = rael.widht / 2;
            let x_smt = rael.widht / 8;
            let another_x_smt = (rael.widht * 7) / 8;
            scenario.x = x_smt.into();
            scenario.set_text(
                rael,
                &vec![StyledText {
                    content: name.clone(),
                    fg: Color::new(255, 255, 255),
                }],
            );
            scenario.x = (another_x_smt as u32 - scenario.figlet.get_char_widths(&time)) as usize;
            scenario.set_text(
                rael,
                &vec![StyledText {
                    content: time.clone(),
                    fg: Color::new(255, 255, 255),
                }],
            );
            scenario.y += 16;
            scenario.x = x_smt.into();
            scenario.set_text(
                rael,
                &vec![StyledText {
                    content: map_name.clone(),
                    fg: Color::new(255, 255, 255),
                }],
            );
            scenario.y = (y + 3) as usize;
            scenario.figlet = FIGfont::from_file("./src/underterm/default.flf").unwrap();
            scenario.is_centered_x = true;
            scenario.set_text(
                rael,
                &vec![StyledText {
                    content: level_of_violence.clone(),
                    fg: Color::new(255, 255, 255),
                }],
            );
            scenario.y = (y + 50).into();
            scenario.is_centered_x = false;
            for (i, btn) in texts.iter().enumerate() {
                if i == 0 {
                    scenario.x = (rael.widht / 3) as usize;
                } else if i == 1 {
                    scenario.x = (((rael.widht * 2) / 3)
                        - scenario.figlet.get_char_widths(&btn.content) as u16)
                        as usize;
                } else if i == 2 {
                    scenario.y = (y + 56).into();
                    scenario.is_centered_x = true;
                }
                scenario.set_text(rael, &vec![btn.clone()]);
            }
        }
    }
}
