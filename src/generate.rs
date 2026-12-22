use std::{collections::HashMap, str::Lines};

use crate::{
    directives::{Directive, parse_int},
    instructions::Instruction,
    label::Label,
    lines::{Line, LineType},
};

//(init regions, errors, dbg_file)
pub fn generate_init_regions(
    lines: &[(u32, Line)],
    source_lines: Lines<'_>,
    label_map: &HashMap<Label, u32>,
) -> (Vec<(u32, Vec<u8>)>, Vec<String>, String) {
    let mut errors = Vec::new();
    let mut regions = Vec::new();
    let mut curr_region: Option<(u32, Vec<u8>)> = None;
    let mut curr_base = None;
    let mut dbg_file = String::new();
    let source_lines = source_lines.collect::<Vec<_>>();

    for (address, line) in lines.iter() {
        let source_line = source_lines[line.line_number];
        let mut line = line.clone();
        if let LineType::Directive(dir) = &line.data {
            if let Directive::Base(label) = dir {
                if let Ok(label) = Label::from_str(label)
                    && let Some(base_address) = label_map.get(&label)
                {
                    curr_base = Some(*base_address);
                } else {
                    //try as raw value
                    let (base_address, num_chars) = parse_int(label);
                    if num_chars != label.len() {
                        errors.push(format!(
                            "Error processing BASE directive on line {}: Invalid label or value",
                            line.line_number + 1
                        ));
                        continue;
                    }
                    curr_base = Some(base_address);
                }
            }
            if let Directive::NoBase = dir {
                curr_base = None;
            }

            let res = Directive::into_line(dir.clone(), label_map);
            match res {
                Ok(new_line) => line.data = new_line,
                Err(err) => {
                    errors.push(format!(
                        "Error processing directive on line {}: {}",
                        line.line_number + 1,
                        err
                    ));
                    continue;
                }
            }
        }

        let bytes = match line.data {
            LineType::Directive(_directive) => unreachable!("directives resolved above"),
            LineType::Instruction1(instruction) => Instruction::into_binary_1(instruction),
            LineType::Instruction2(instruction, operands) => {
                let res = Instruction::into_binary_2(instruction, operands.0, operands.1);
                match res {
                    Ok(bytes) => bytes,
                    Err(err) => {
                        errors.push(format!(
                            "Error processing instruction on line {}: {}",
                            line.line_number + 1,
                            err
                        ));
                        continue;
                    }
                }
            }
            LineType::Instruction34(instruction, instruction34_options) => {
                let res = Instruction::into_binary_34(
                    instruction,
                    &instruction34_options,
                    *address,
                    label_map,
                    curr_base,
                );
                match res {
                    Ok(bytes) => bytes,
                    Err(err) => {
                        errors.push(format!(
                            "Error processing instruction on line {}: {}",
                            line.line_number + 1,
                            err
                        ));
                        continue;
                    }
                }
            }
            LineType::InitBytes(items) => items,
            LineType::ResBytes(_) => {
                dbg_file.push_str(&format!("                | {}\n", source_line));
                continue;
            }
            LineType::Empty => {
                dbg_file.push_str(&format!("                | {}\n", source_line));
                continue;
            }
        };

        let instr_bytes = bytes.len();
        let extra_padding = 8 - (instr_bytes * 2);
        let bytes_string = bytes
            .iter()
            .map(|b| format!("{:02X}", b))
            .collect::<String>();
        //format: Address 6, padding 1, instr bytes 6 (padding if needed), padding 1, source line
        dbg_file.push_str(&format!(
            "{:06X} {:0width$}{} | {}\n",
            address,
            bytes_string,
            " ".repeat(extra_padding),
            source_line,
            width = instr_bytes * 2
        ));

        if let Some((region_start, region_bytes)) = &mut curr_region {
            if *region_start + region_bytes.len() as u32 == *address {
                region_bytes.extend(bytes);
                continue;
            } else {
                regions.push((*region_start, region_bytes.clone()));
            }
        }

        curr_region = Some((*address, bytes.to_vec()));
    }

    if let Some((region_start, region_bytes)) = curr_region {
        regions.push((region_start, region_bytes));
    }

    (regions, errors, dbg_file)
}

#[allow(clippy::needless_late_init)]
pub fn generate_file(
    regions: Vec<(u32, Vec<u8>)>,
    program_name: Label,
    first_instruction_address: u32,
    lines: &[(u32, Line)],
) -> Vec<u8> {
    let mut obj_file = Vec::new();

    //write header
    obj_file.push(b'H');
    obj_file.extend(program_name.get_bytes());
    obj_file.extend(to_hex_string(regions.first().unwrap().0).as_bytes());

    let mut smallest_address = u32::MAX;
    let mut largest_address = 0;
    for (address, bytes) in &regions {
        if *address < smallest_address {
            smallest_address = *address;
        }
        if *address + bytes.len() as u32 > largest_address {
            largest_address = *address + bytes.len() as u32;
        }
    }
    let total_length = largest_address - smallest_address;
    obj_file.extend(to_hex_string(total_length).as_bytes());
    obj_file.push(b'\n');

    //write text records
    for (address, bytes) in regions {
        //max 60 columns of code
        //max 30 bytes of code per text record
        let chunks = bytes.chunks(30);
        for chunk in chunks.enumerate() {
            obj_file.push(b'T');
            obj_file.extend(to_hex_string(address + (chunk.0 as u32 * 30)).as_bytes());
            // obj_file.extend(to_hex_string(chunk.1.len() as u32).as_bytes());
            obj_file.extend(format!("{:02X}", chunk.1.len()).as_bytes());
            //each byte to hex string, 2 nibbles
            for byte in chunk.1 {
                obj_file.extend(format!("{:02X}", byte).as_bytes());
            }
            obj_file.push(b'\n');
        }
    }

    //debug records. Format:
    //B
    //Address: 6 columns
    //type: 1 column, C for code, B for byte, W for word, F for float
    //name: 6 columns
    //count: 6 columns - skip for code
    //Search through lines for all labels, continue from each label until the first
    //Instruction1/2/34 or Byte/Word/Float/Res (Res assume RESB). Generate a record for that label.
    //Multiple labels may belong to the same address. If none of those follow a label, don't
    //generate a record
    let mut pending_labels = Vec::new();
    for (line_address, line) in lines {
        if let Some(label) = &line.label {
            pending_labels.push((*label, *line_address));
        }

        let type_; //character for the type of record
        let count; //count of bytes for the record, only for non-code records
        match &line.data {
            LineType::Instruction1(_)
            | LineType::Instruction2(_, _)
            | LineType::Instruction34(_, _) => {
                type_ = b'C';
                count = 0;
            }
            LineType::InitBytes(bytes) => {
                type_ = b'B';
                count = bytes.len() as u32;
            }
            LineType::Directive(Directive::Word(_)) => {
                type_ = b'W';
                count = 1;
            }
            LineType::Directive(Directive::Float(_)) => {
                type_ = b'F';
                count = 1;
            }
            LineType::Directive(Directive::Res(num)) => {
                type_ = b'B';
                count = *num;
            }
            _ => continue,
        }

        for pending_label in &pending_labels {
            obj_file.push(b'B');
            obj_file.extend(to_hex_string(pending_label.1).as_bytes());
            obj_file.push(type_);
            obj_file.extend(pending_label.0.get_bytes());
            if type_ != b'C' {
                obj_file.extend(to_hex_string(count).as_bytes());
            }
            obj_file.push(b'\n');
        }

        pending_labels.clear();
    }

    //end record
    obj_file.push(b'E');
    obj_file.extend(to_hex_string(first_instruction_address).as_bytes());
    obj_file.push(b'\n');

    obj_file
}

pub fn to_hex_string(num: u32) -> String {
    format!("{:06X}", num)
}
