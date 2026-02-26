mod app;
mod cli;
mod diff_engine;
mod diff_list;
mod model;
mod tui;
mod ui;

use std::io;

use clap::Parser;

use crate::{
    app::App,
    cli::Args,
    diff_engine::{build_diff_model, read_file_input},
    model::AppExit,
    tui::run_tui,
};

fn run() -> io::Result<AppExit> {
    let args = Args::parse();

    let left_file = read_file_input(&args.left)?;
    let right_file = read_file_input(&args.right)?;

    let model = build_diff_model(&left_file, &right_file);
    let keep_trailing_newline = left_file.has_trailing_newline || right_file.has_trailing_newline;

    let mut app = App::new(
        args.left,
        args.right,
        args.output,
        model.line_store,
        model.rows,
        model.diff_list,
        keep_trailing_newline,
    );

    run_tui(&mut app)
}

fn main() {
    match run() {
        Ok(AppExit::Saved(path)) => {
            println!("Merged file written to {}", path.display());
        }
        Ok(AppExit::Quit) => {
            println!("Exited without writing output");
        }
        Err(err) => {
            eprintln!("Error: {err}");
            std::process::exit(1);
        }
    }
}
