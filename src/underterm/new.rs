use std::thread::sleep;
use std::time::Duration;

use rael::Color;

use crate::underterm;
use crate::underterm::fonts::{Scenario, StyledText};
use crate::Rael;

pub async fn new(rael: &mut Rael) -> underterm::Map {
    rael.force_clear();
    let mut scenario = Scenario::new(
        Color::new(0, 0, 0),
        (0, 2, 1),
        Some((true, false)),
        "./src/underterm/default.flf",
        1000,
    );
    let columns = 7;
    let cell_w = 8;
    let cell_h = 8;

    loop {
        scenario.y = 2;
        scenario.is_centered_x = true;
        scenario.set_text(
            rael,
            &vec![StyledText {
                content: "Name the fallen human".to_string(),
                fg: Color::new(255, 255, 255),
            }],
        );
        scenario.is_centered_x = false;

        for i in 0..52 {
            let col = i % columns;
            let row = i / columns;

            scenario.x = col * cell_w + 3;
            scenario.y = row * cell_h + 3;

            scenario.set_text(
                rael,
                &vec![StyledText {
                    content: (if i < 27 {
                        b'A' + (i % 26) as u8
                    } else {
                        b'a' + (i % 26) as u8
                    } as char)
                        .to_string(),
                    fg: Color::new(255, 255, 255),
                }],
            );
        }

        let _ = rael.render(None).await;
        rael.clear();
        sleep(Duration::from_secs(30));
    }
}
