mod dotto;
use anyhow::Context;
use crossterm::{
    cursor, execute, queue,
    style::{Color, Print, PrintStyledContent, SetBackgroundColor, Stylize},
    terminal::{Clear, ClearType},
};
use std::io::{self, Stdout, Write, stdout};

struct GameState {
    last_log: String,
    board_size: u16,
}

fn draw_ui(out: &mut Stdout, state: &GameState) -> io::Result<()> {
    for _ in 0..state.board_size {
        for _ in 0..state.board_size {
            queue!(out, PrintStyledContent("/".blue()), Print(" "))?;
        }
        queue!(out, Print("\n"))?;
    }
    queue!(
        out,
        Print("-".repeat((state.board_size * 2) as usize)),
        Print("\n")
    )?;
    queue!(
        out,
        cursor::MoveTo(0, state.board_size + 1),
        Clear(ClearType::CurrentLine),
        PrintStyledContent(" LOG: ".black().on_white()),
        Print(format!(" {}", state.last_log))
    )?;

    out.flush()
}

fn main() -> anyhow::Result<()> {
    let mut out = stdout();
    let state = GameState {
        last_log: "System Initialized".to_string(),
        board_size: 5,
    };

    execute!(
        out,
        Clear(ClearType::All),
        cursor::Hide,
        SetBackgroundColor(Color::Black),
    )
    .context("Setup failed")?;
    execute!(out, Print("Welcome to dotto!\n"))?;
    draw_ui(&mut out, &state).context("Initial draw failed")?;
    let _dotto: dotto::Dotto = dotto::Dotto::new();

    Ok(())
}
