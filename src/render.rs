use crossterm::{
    cursor,
    style::{self, Color, Stylize},
    terminal::{self, BeginSynchronizedUpdate, Clear, EndSynchronizedUpdate},
    ExecutableCommand, QueueableCommand
};
use chrono::{Datelike, Days, Weekday};
use std::io::Result;
use crate::{App, Task, Subject};

fn task_color(task: &Task) -> Color {
    let color: (u8, u8, u8) = match task.subject {
        Subject::Film => (255, 127, 127),
        Subject::Physics => (0, 255, 0),
        Subject::Stats => (0, 255, 255),
        Subject::APUSH => (255, 0, 0),
        Subject::Compsci => (0, 0, 255),
        Subject::Lang => (255, 255, 0),
        Subject::None => (127, 127, 127),
    };

    return Color::Rgb{ r: color.0, g: color.1, b: color.2 };
}

impl App {
    pub fn clear_tab(&mut self) {
        for i in 1..(self.width - 2) {
            for j in 4..(self.height - 1) {
                self.screen_text[j][i] = ' ';
                self.screen_color[j][i] = Color::White;
            }
        }
    }

    pub fn switch_tab(&mut self, backward: bool) {
        self.tab += match backward { false => 1, true => 3 };
        self.tab %= 4;

        self.clear_tab();
        match self.tab {
            0 => self.render_today_tab(),
            1 => self.render_week_tab(),
            2 => self.render_month_tab(),
            3 => self.render_entry_tab(),
            _ => {}, // this will never happen
        }
        self.render_tabs();
    }

    pub fn render_today_tab(&mut self) {

    }

    pub fn render_week_tab(&mut self) {
        let vertical_spacing: usize = (self.height - 5) / 7;

        for i in 0..7 {
            let row = vertical_spacing * (i) + 4;
            for j in 9..(self.width - 3) {
                self.screen_text[row][j] = '─';
            }
            self.screen_text[row][self.width - 3] = '┤';
        }

        self.render_string(" Sunday ",    1, vertical_spacing * 0 + 4);
        self.render_string(" Monday ",    1, vertical_spacing * 1 + 4);
        self.render_string(" Tuesday ",   1, vertical_spacing * 2 + 4);
        self.render_string(" Wednesday ", 1, vertical_spacing * 3 + 4);
        self.render_string(" Thursday ",  1, vertical_spacing * 4 + 4);
        self.render_string(" Friday ",    1, vertical_spacing * 5 + 4);
        self.render_string(" Saturday ",  1, vertical_spacing * 6 + 4);

        let (weekday, width) = match self.today.weekday(){
            Weekday::Sun => (0, 8),
            Weekday::Mon => (1, 8),
            Weekday::Tue => (2, 8),
            Weekday::Wed => (3, 11),
            Weekday::Thu => (4, 10),
            Weekday::Fri => (5, 8),
            Weekday::Sat => (6, 10),
        };
        let y = weekday * vertical_spacing + 4;
        self.color_area(Color::Rgb{r: 255, g: 200, b: 50 }, 1 + width, y, self.width - 3, y);

        let mut tasks_by_weekday: [Vec<Task>; 7] = [Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()];
        for task in &self.tasks {
            if task.date.week(Weekday::Sun) == self.today.week(Weekday::Sun) {
                let task_weekday = match task.date.weekday(){
                    Weekday::Sun => 0,
                    Weekday::Mon => 1,
                    Weekday::Tue => 2,
                    Weekday::Wed => 3,
                    Weekday::Thu => 4,
                    Weekday::Fri => 5,
                    Weekday::Sat => 6,
                };
                tasks_by_weekday[task_weekday].push(task.clone());
            }
        }

        for weekday in 0..7 {
            let y = weekday * vertical_spacing + 4 + (vertical_spacing / 2);
            let tasks = &tasks_by_weekday[weekday];
            if tasks.len() == 1 {
                self.render_string("██ ", 2, y);
                self.render_string(&tasks[0].description, 5, y);
                self.color_area(task_color(&tasks[0]), 2, y, 3, y);
            } else if tasks.len() > 1 {
                let mut width = 0;
                for i in 0..tasks.len() {
                    width += 6;
                    width += tasks[i].description.len();
                }
                width -= 3;
                let mut minimized = 0;
                while width > (self.width - 3) {
                    width = 0;
                    for i in 0..tasks.len() {
                        width += 5;
                        if i < (tasks.len() - minimized) {
                            width += tasks[i].description.len() + 1;
                        }
                    }
                    minimized += 1;
                }
                if minimized > 0 { minimized -= 1; }
                let mut x = 2;
                for i in 0..tasks.len() {
                    self.screen_text[y][x - 2] = '│';
                    self.render_string("██ ", x, y);
                    self.color_area(task_color(&tasks[i]), x, y, x + 1, y);
                    x += 5;

                    if i < (tasks.len() - minimized) {
                        self.render_string(&tasks[i].description, x - 2, y);
                        x += tasks[i].description.len() + 1;
                    }
                }
            }
        }
    }

    pub fn render_month_tab(&mut self) {
        let mut min_week = self.today.week(Weekday::Sun);
        while min_week.last_day().month() == self.today.month() {
            min_week = min_week.first_day().checked_sub_days(Days::new(7)).expect("date error?").week(Weekday::Sun); // this is just min_week--;
        }
        min_week = min_week.first_day().checked_add_days(Days::new(7)).expect("date error??").week(Weekday::Sun); // min_week++;

        let mut first_day = min_week.first_day();
        let mut day_offset = 0;
        while first_day.day() != 1 {
            first_day = first_day.checked_add_days(Days::new(1)).unwrap();
            day_offset += 1;
        }
        let last_day = day_offset + min_week.last_day().num_days_in_month() as usize;
        let reduced = last_day <= 35;
        let max_week = min_week.first_day().checked_add_days(Days::new(if reduced {28} else {35})).expect("date error???").week(Weekday::Sun); // max_week = min_week + 4 or 5

        let horizontal_spacing = (self.width - 4) / 7;
        let rows = if reduced {5} else {6};
        let vertical_spacing = (self.height - 6) / rows;
        let right = horizontal_spacing * 7 + 1;
        let bottom = vertical_spacing * rows + 4;

        self.screen_text[4][1] = '┌';
        self.screen_text[4][right] = '┐';
        self.screen_text[bottom][1] = '└';
        self.screen_text[bottom][right] = '┘';

        for i in 2..right {
            self.screen_text[4][i] = '─';
            self.screen_text[bottom][i] = '─';
        }

        for i in 5..bottom {
            self.screen_text[i][1] = '│';
            self.screen_text[i][right] = '│';
        }

        for i in 1..7 {
            let column = horizontal_spacing * i + 1;
            self.screen_text[4][column] = '┬';
            for j in 5..bottom {
                self.screen_text[j][column] = '│';
            }
            self.screen_text[bottom][column] = '┴';
        }

        for i in 1..rows {
            let row = vertical_spacing * i + 4;
            self.screen_text[row][1] = '├';
            for j in 2..right {
                if j % horizontal_spacing == 1 {
                    self.screen_text[row][j] = '┼';
                } else {
                    self.screen_text[row][j] = '─';
                }
            }
            self.screen_text[row][right] = '┤';
        }

        for i in 0..self.tasks.len() {
            let task = &self.tasks[i];
            if task.date >= min_week.first_day() && task.date <= max_week.last_day() {
                let mut row = 0;
                while task.date >= min_week.last_day().checked_add_days(Days::new(7 * row)).expect("date error????") {
                    row += 1;
                }
            }
        }

        for i in 0..self.today.num_days_in_month() as usize {
            self.render_string(
                format!("{}", i + 1).as_str(),
                3 + horizontal_spacing * ((i + day_offset) % 7),
                4 + vertical_spacing *   ((i + day_offset) / 7)
            );
        }

        if day_offset > 0 {
            for i in 0..day_offset {
                self.render_string(
                    format!("{}",
                        min_week.first_day().num_days_in_month() as usize + i - day_offset + 1
                    ).as_str(),
                    3 + horizontal_spacing * (i % 7),
                    4 + vertical_spacing   * (i / 7)
                );
                self.screen_text[4 + vertical_spacing][i * horizontal_spacing + 1] = '┬';
            }

            self.screen_text[4 + vertical_spacing][1] = '┌';
            self.screen_text[4][day_offset * horizontal_spacing + 1] = '┌';
            self.dim_area(
                1,
                4,
                day_offset * horizontal_spacing,
                vertical_spacing + 3
            )
        }

        if reduced && last_day != 35 {
            for i in (last_day % 7 + 1)..7 {
                self.screen_text[bottom - vertical_spacing][horizontal_spacing * i + 1] = '┴';
            }
            for i in last_day..35 {
                self.render_string(
                    format!("{}", i - last_day + 1).as_str(),
                    3 + horizontal_spacing * (i % 7),
                    bottom - vertical_spacing
                );
                self.dim_area(
                    3 + horizontal_spacing * (i % 7),
                    bottom - vertical_spacing,
                    3 + horizontal_spacing * (i % 7),
                    bottom - vertical_spacing + 1
                );
            }
            self.dim_area(
                2 + horizontal_spacing * (last_day % 7),
                5 + vertical_spacing   * 4,
                right,
                4 + vertical_spacing   * 5
            );
            self.screen_text[bottom][1 + horizontal_spacing * (last_day % 7)] = '┘';
            self.screen_text[4 + vertical_spacing * 4][right] = '┘';
        } else if !reduced {
            for i in (last_day % 7 + 1)..7 {
                self.screen_text[bottom - vertical_spacing][horizontal_spacing * i + 1] = '┴';
            }
            for i in last_day..42 {
                self.render_string(
                    format!("{}", i - last_day + 1).as_str(),
                    3 + horizontal_spacing * (i % 7),
                    bottom - vertical_spacing
                );
                self.dim_area(
                    3 + horizontal_spacing * (i % 7),
                    bottom - vertical_spacing,
                    3 + horizontal_spacing * (i % 7),
                    bottom - vertical_spacing + 1
                );
            }
            self.screen_text[bottom - vertical_spacing][right] = '┘';
            self.screen_text[bottom][(last_day % 7) * horizontal_spacing + 1] = '┘';
            self.dim_area(
                2 + horizontal_spacing * (last_day % 7),
                5 + vertical_spacing * 5,
                right,
                bottom
            );
        }
    }

    pub fn render_entry_tab(&mut self) {

    }

    pub fn resize(&mut self, new_width: usize, new_height: usize) {
        if new_height > self.height {
            self.screen_text.resize(new_height, vec![' '; new_width]);
        }
        if new_width > self.width {
            for row in &mut self.screen_text {
                row.resize(new_width, ' ');
            }
        }

        self.render_frame();
    }

    pub fn render_string(&mut self, string: &str, x: usize, y: usize) {
        let mut chars = string.chars();
        for i in 0..chars.clone().count() {
            self.screen_text[y][x + i] = chars.next().expect("what that wasnt supposed to happen");
        }
    }

    pub fn color_area(&mut self, color: Color, x_min: usize, y_min: usize, x_max: usize, y_max: usize) {
        for i in x_min..=x_max {
            for j in y_min..=y_max {
                self.screen_color[j][i] = color;
            }
        }
    }

    pub fn dim_area(&mut self, x_min: usize, y_min: usize, x_max: usize, y_max: usize) {
        self.color_area(Color::DarkGrey, x_min, y_min, x_max, y_max);
    }

    pub fn render_frame(&mut self) {
        self.screen_text[0][0] = '╭';
        self.screen_text[1][0] = '│';
        self.screen_text[2][0] = '│';

        self.screen_text[1][12] = '│';
        self.screen_text[2][12] = '│';

        self.screen_text[1][24] = '│';
        self.screen_text[2][24] = '│';

        self.screen_text[1][37] = '│';
        self.screen_text[2][37] = '│';

        self.screen_text[0][50] = '╮';
        self.screen_text[1][50] = '│';
        self.screen_text[2][50] = '│';

        self.screen_text[3][0] = '╭';
        self.screen_text[3][self.width - 2] = '╮';
        self.screen_text[self.height - 1][0] = '╰';
        self.screen_text[self.height - 1][self.width - 2] = '╯';

        for i in 1..(self.width - 2) {
            self.screen_text[3][i] = '─';
            self.screen_text[self.height - 1][i] = '─';
        }

        for i in 4..(self.height - 1) {
            self.screen_text[i][0] = '│';
            self.screen_text[i][self.width - 2] = '│';
        }

        self.render_string("Today", 4, 1);
        self.render_string("This Week", 14, 1);
        self.render_string("This Month", 26, 1);
        self.render_string("Add Task", 40, 1);

        // if self.width > 90 {
            // self.render_string("▄▄              ▄  ▄▄   ▄▄▄     ▄▄     ", self.width - 40, 0);
            // self.render_string("█ █ █▀█ █▄▀ ▄▀█ ▀ ▀▄     █  █▀█ █ █ █▀█", self.width - 40, 1);
            // self.render_string("█▄▀ █▄█ █   ▀▄█   ▄▄▀    █  █▄█ █▄▀ █▄█", self.width - 40, 2);
        // }
    }

    pub fn render_tabs(&mut self) {
        for i in 1..50 {
            self.screen_text[0][i] = '─';
            self.screen_text[3][i] = '─';
        }
        self.screen_text[3][50] = '─';

        self.screen_text[3][0] = '╭';
        self.screen_text[0][12] = '┬';
        self.screen_text[0][24] = '┬';
        self.screen_text[0][37] = '┬';

        self.dim_area(0, 0, 50, 2);
        match self.tab {
            0 => {
                self.color_area(Color::White, 0, 0, 12, 2);
                self.screen_text[0][12] = '╮';
                for i in 1..12 {
                    self.screen_text[3][i] = ' ';
                }
                self.screen_text[3][0] = '│';
                self.screen_text[3][12] = '╰';
            },
            1 => {
                self.color_area(Color::White, 12, 0, 24, 2);
                self.screen_text[0][12] = '╭';
                self.screen_text[0][24] = '╮';
                self.screen_text[3][12] = '╯';
                self.screen_text[3][24] = '╰';
                for i in 13..24 {
                    self.screen_text[3][i] = ' ';
                }
            },
            2 => {
                self.color_area(Color::White, 24, 0, 37, 2);
                self.screen_text[0][24] = '╭';
                self.screen_text[0][37] = '╮';
                self.screen_text[3][24] = '╯';
                self.screen_text[3][37] = '╰';
                for i in 25..37 {
                    self.screen_text[3][i] = ' ';
                }
            },
            3 => {
                self.color_area(Color::White, 37, 0, 50, 2);
                self.screen_text[0][37] = '╭';
                self.screen_text[3][37] = '╯';
                self.screen_text[3][50] = '╰';
                for i in 38..50 {
                    self.screen_text[3][i] = ' ';
                }
            },
            _ => {}
        }
    }

    pub fn draw(&mut self) -> Result<()> {
        self.stdout.execute(BeginSynchronizedUpdate)?;
        self.stdout.queue(Clear(terminal::ClearType::Purge))?;
        self.stdout.queue(cursor::MoveTo(0, 0))?;

        for y in 0..self.height {
            for x in 0..self.width {
                let mut content = self.screen_text[y][x].with(self.screen_color[y][x]);

                if self.supports_colors {
                    let intensity = (
	    		    	(8. *
                            f64::sin(
	    		    		x as f64 * 0.1
	    		    		- y as f64 * 0.15
	    		    		+ self.start.elapsed().as_secs_f64() * 3.)
                        ) as i8
                        + 30
                    ) as u8;
                    content = content.on(style::Color::Rgb{r: intensity, g: 0, b: intensity})
                }
                self.stdout.queue(style::PrintStyledContent(content))?;
            }
            self.stdout.execute(cursor::MoveToNextLine(1))?;
        }
        self.stdout.execute(EndSynchronizedUpdate)?;
        return Ok(());
    }
}
