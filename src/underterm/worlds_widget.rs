use rael::{Color, Rael};

use crate::underterm::{
    figlet::FIGfont,
    fonts::{Scenario, StyledText},
};

pub struct World {
    pub name: String,
    pub level_of_violence: String,
    pub time: String,
    pub map_name: String,
}

impl World {
    pub fn draw_world(&self, rael: &mut Rael, y: u16, texts: Vec<StyledText>) {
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
                content: self.name.clone(),
                fg: Color::new(255, 255, 255),
            }],
        );
        scenario.x = (another_x_smt as u32 - scenario.figlet.get_char_widths(&self.time)) as usize;
        scenario.set_text(
            rael,
            &vec![StyledText {
                content: self.time.clone(),
                fg: Color::new(255, 255, 255),
            }],
        );
        scenario.y += 16;
        scenario.x = x_smt.into();
        scenario.set_text(
            rael,
            &vec![StyledText {
                content: self.map_name.clone(),
                fg: Color::new(255, 255, 255),
            }],
        );
        scenario.y = (y + 3) as usize;
        scenario.figlet = FIGfont::from_file("./src/underterm/default.flf").unwrap();
        scenario.is_centered_x = true;
        scenario.set_text(
            rael,
            &vec![StyledText {
                content: self.level_of_violence.clone(),
                fg: Color::new(255, 255, 255),
            }],
        );
        scenario.y = (y + 50).into();
        scenario.is_centered_x = false;
        for (i, btn) in texts.iter().enumerate() {
            if i == 0 {
                scenario.x = (rael.widht / 8) as usize;
            } else if i == 1 {
                scenario.x = ((rael.widht * 6) / 8) as usize;
            } else if i == 2 {
                scenario.y = (y + 56).into();
                scenario.is_centered_x = true;
            }
            scenario.set_text(rael, &vec![btn.clone()]);
        }
    }
}
