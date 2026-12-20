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
        Ok(line) => Some(line),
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

    let mut parsed_dbg_file = String::new();
    for line in &lines {
        parsed_dbg_file.push_str(&format!("{:04} | {:?}\n", line.line_number + 1, line.data));
    }

    let (lines_with_addresses, (program_name, first_instruction_address), label_map, errors) =
        label::resolve_labels(lines);
    if !errors.is_empty() {
        for error in errors {
            eprintln!("Error: {}", error);
        }
        includes_errors = true;
    }

    let (regions, errors, dbg_compiled_file) =
        generate::generate_init_regions(&lines_with_addresses, contents.lines(), &label_map);
    if !errors.is_empty() {
        for error in errors {
            eprintln!("Error: {}", error);
        }
        includes_errors = true;
    }

    //accumulate errors up to this point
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
    let output_filename_object = format!("{}.obj", output_filename_no_suffix);
    let output_filename_compiled_dbg = format!("{}_compiled.txt", output_filename_no_suffix);
    let output_filename_parsed_dbg = format!("{}_parsed.txt", output_filename_no_suffix);

    std::fs::write(&output_filename_object, file).unwrap_or_else(|err| {
        eprintln!("Error writing file {}: {}", output_filename_object, err);
        std::process::exit(1);
    });
    std::fs::write(&output_filename_compiled_dbg, dbg_compiled_file).unwrap_or_else(|err| {
        eprintln!(
            "Error writing file {}: {}",
            output_filename_compiled_dbg, err
        );
        std::process::exit(1);
    });
    std::fs::write(&output_filename_parsed_dbg, parsed_dbg_file).unwrap_or_else(|err| {
        eprintln!("Error writing file {}: {}", output_filename_parsed_dbg, err);
        std::process::exit(1);
    });
}
