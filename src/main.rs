use crossterm::{
    cursor,
    event::{poll, read, Event::{Key, Resize}, KeyCode},
    style::{self, Color},
    terminal::{self, Clear},
    ExecutableCommand,
};
use chrono::NaiveDate;
use std::{
    io::{stdout, Result, Stdout}, time::{Duration, Instant}, vec
};

mod render;

const FRAMETIME: f64 = 1./12.;

#[derive(Clone, Copy)]
enum Subject {
    Film,
    Physics,
    Stats,
    APUSH,
    Compsci,
    Lang,
    None,
}

#[derive(Clone)]
struct Task {
    subject: Subject,
    description: String,
    date: chrono::NaiveDate,
}

impl Task {
    fn new(subject: Subject, description: &str, year: i32, month: u32, day: u32) -> Task {
        return Task {
            subject,
            description: description.to_string(),
            date: NaiveDate::from_ymd_opt(year, month, day).expect(format!("{month}/{day}/{year} is not a valid date").as_str()),
        };
    }
}

struct App {
    stdout: Stdout,
    supports_colors: bool,
    screen_text: Vec<Vec<char>>,
    screen_color: Vec<Vec<Color>>,
    running: bool,
    start: Instant,
    tab: usize,
    tasks: Vec<Task>,
    width: usize,
    height: usize,
    today: NaiveDate
}


fn main() -> Result<()> {
    let mut stdout = stdout();
    let tasks = vec![
        Task::new(Subject::Stats, "Homework 2", 2026, 9, 16),
        Task::new(Subject::APUSH, "AMSCO MCQs + SAQ Pg. 22", 2026, 9, 17),
    ];
    let (width, height) = terminal::size()?;

    stdout.execute(terminal::EnterAlternateScreen)?;
    terminal::enable_raw_mode()?;
    stdout.execute(cursor::Hide)?;
    stdout.execute(terminal::DisableLineWrap)?;

    let supports_colors = style::available_color_count() >= 256;
    let mut app = App::new(stdout, supports_colors, tasks, width as usize, height as usize);
    app.run()?;

    terminal::disable_raw_mode()?;
    println!("bye bye");
    return Ok(());
}

impl App {
    fn new(stdout: Stdout, colored: bool, tasks: Vec<Task>, width: usize, height: usize) -> App {
        return App {
            stdout,
            supports_colors: colored,
            screen_text: vec![vec![' '; width]; height],
            screen_color: vec![vec![Color::White; width]; height],
            running: true,
            start: Instant::now(),
            tab: 0,
            tasks,
            width,
            height,
            today: chrono::Local::now().date_naive()
        };
    }

    fn run(&mut self) -> Result<()> {
        self.render_frame();
        self.render_tabs();

        while self.running {
            if self.supports_colors { self.draw()?; }
            self.handle_input()?;
        }
        return Ok(());
    }

    fn exit(&mut self) -> Result<()> {
        self.running = false;
        self.stdout.execute(Clear(terminal::ClearType::All))?;
        self.stdout.execute(terminal::LeaveAlternateScreen)?;
        return Ok(());
    }

    fn handle_input(&mut self) -> Result<()> {
        if self.running {
            if poll(Duration::from_secs_f64(FRAMETIME - (self.start.elapsed().as_secs_f64() % FRAMETIME)))? {
                match read()? {
                    Key(key) => match key.code {
                        KeyCode::Char('q') | KeyCode::Char('Q') => self.exit()?,
                        KeyCode::Tab => self.switch_tab(false),
                        KeyCode::BackTab => self.switch_tab(true),
                        // KeyCode::Right => if self.cursor.0 < self.width { self.cursor.0 += 1 },
                        // KeyCode::Left => if self.cursor.0 > 0 { self.cursor.0 -= 1 },
                        // KeyCode::Down => if self.cursor.1 < self.height { self.cursor.1 += 1 },
                        // KeyCode::Up => if self.cursor.1 > 0 { self.cursor.1 -= 1 },
                        _ => {}
                    },

                    Resize(width, height) => self.resize(width as usize, height as usize),

                    _ => {}
                }
            }
        }
        return Ok(());
    }
}
