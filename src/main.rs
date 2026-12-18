use std::{env::args, process::exit};

use crate::{generate::generate_file, lines::Line};

mod directives;
mod generate;
mod instructions;
mod label;
mod lines;

fn main() {
    let args = args().collect::<Vec<String>>();
    if args.len() < 2 {
        eprintln!("Usage: {} <name>", args[0]);
        std::process::exit(1);
    }

    let filename = &args[1];
    let contents = std::fs::read_to_string(filename).unwrap_or_else(|err| {
        eprintln!("Error reading file {}: {}", filename, err);
        std::process::exit(1);
    });

    let lines = contents.lines().enumerate();
    let mut includes_errors = false;
    let lines = lines.map(|(index, l)| (index, Line::parse_line(index, l)));
    let lines = lines.filter_map(|(index, line)| match line {
        Ok(Some(line)) => Some(line),
        Ok(None) => None,
        Err(err) => {
            eprintln!("Error on line line {}: {}", index + 1, err);
            includes_errors = true;
            None
        }
    });
    let mut lines = lines.collect::<Vec<_>>();
    if let Err(e) = directives::handle_ltorg(&mut lines) {
        eprintln!("Error handling LTORG: {}", e);
        includes_errors = true;
    }

    let (lines_with_addresses, (program_name, first_instruction_address), label_map, errors) =
        label::resolve_labels(lines);
    if !errors.is_empty() {
        for error in errors {
            eprintln!("Error: {}", error);
        }
        includes_errors = true;
    }

    let (regions, errors) = generate::generate_init_regions(&lines_with_addresses, &label_map);
    if !errors.is_empty() {
        for error in errors {
            eprintln!("Error: {}", error);
        }
        includes_errors = true;
    }

    if includes_errors {
        exit(1);
    }

    if regions.is_empty() {
        eprintln!("Error: Nothing to generate");
        exit(1);
    }

    let file = generate_file(
        regions,
        program_name,
        first_instruction_address,
        &lines_with_addresses,
    );

    let output_filename_no_suffix = filename.trim_end_matches(".asm");
    let output_filename = format!("{}.obj", output_filename_no_suffix);
    std::fs::write(&output_filename, file).unwrap_or_else(|err| {
        eprintln!("Error writing file {}: {}", output_filename, err);
        std::process::exit(1);
    });
}
