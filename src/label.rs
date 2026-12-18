use std::{collections::HashMap, fmt::Display};

use crate::{
    directives::Directive,
    lines::{Line, LineType},
};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Hash)]
pub struct Label([u8; 6]);

impl Label {
    pub fn from_str(s: &str) -> Result<Self, String> {
        if s.len() > 6 {
            return Err(format!("Label {} is too long", s));
        }
        let mut label_storage = [b' '; 6];
        let label_len = s.len();
        label_storage[..label_len].copy_from_slice(s.as_bytes());
        Ok(Label(label_storage))
    }

    //returns a string, always exactly 6 ascii chars
    #[allow(clippy::inherent_to_string_shadow_display)]
    pub fn to_string(self) -> String {
        let s = unsafe { std::str::from_utf8_unchecked(&self.0) };
        s.to_string()
    }

    pub fn get_bytes(&self) -> [u8; 6] {
        self.0
    }

    pub fn from_bytes(bytes: [u8; 6]) -> Self {
        let mut label = Label(bytes);
        //replace null with space
        for b in &mut label.0 {
            if *b == 0 {
                *b = b' ';
            }
        }
        label
    }
}

impl Display for Label {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = std::str::from_utf8(&self.0).map_err(|_| std::fmt::Error)?;
        write!(f, "{}", s)
    }
}

// (lines with addresses, (program name, first instruction address), label to address map, errors)
pub fn resolve_labels(
    data: Vec<Line>,
) -> (
    Vec<(u32, Line)>,
    (Label, u32),
    HashMap<Label, u32>,
    Vec<String>,
) {
    let mut start_address = 0;
    let mut first_instruction_address = 0;
    let mut program_name: Label = Label(*b"PROG  ");
    let mut errors = Vec::new();

    //find start and end directives
    let mut start_found = false;
    let mut end_found = false;
    for line in &data {
        if let LineType::Directive(Directive::Start(prog_name, addr)) = line.data {
            if start_found {
                errors.push(format!(
                    "Multiple START directives found (line {} and line {})",
                    start_address, line.line_number
                ));
                continue;
            }
            start_found = true;
            start_address = addr;
            program_name = prog_name;
        }
        if let LineType::Directive(Directive::End(exe_addr)) = line.data {
            if end_found {
                errors.push(format!(
                    "Multiple END directives found (line {} and line {})",
                    first_instruction_address, line.line_number
                ));
                continue;
            }
            end_found = true;
            first_instruction_address = exe_addr;
        }
    }

    let mut current_address = start_address;
    let mut label_map = HashMap::new();
    let mut lines_with_addresses = Vec::new();
    for line in data {
        if let LineType::Directive(Directive::Org(new_addr)) = line.data {
            current_address = new_addr;
        }
        if let LineType::Directive(Directive::Equ(label, value)) = line.data {
            if label_map.contains_key(&label) {
                errors.push(format!("Duplicate label {}", label));
            }
            label_map.insert(label, value);
        }

        if let Some(label) = line.label {
            if label_map.contains_key(&label) {
                errors.push(format!("Duplicate label {}", label));
            }
            label_map.insert(label, current_address);
        }
        lines_with_addresses.push((current_address, line.clone()));
        current_address += line.data.num_bytes();
    }

    (
        lines_with_addresses,
        (program_name, first_instruction_address),
        label_map,
        errors,
    )
}
