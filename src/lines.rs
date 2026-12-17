use crate::directives::Directive;
use crate::instructions::Instruction;
use crate::label::Label;

pub enum LineType {
    Directive(Directive),
    Instruction(Instruction, String), //instruction, operand
    InitBytes(Box<[u8]>),
    ResBytes(u32),
    Empty, //label only
}

struct Line {
    label: Option<Label>,
    data: LineType,
}

impl Line {
    pub fn parse_line(line: &str) -> Result<Option<Self>, String> {
        let mut parts = line.split_whitespace().collect::<Vec<_>>();
        if parts.is_empty() {
            return Ok(None);
        }

        //has at least 1 char
        let label = if line
            .chars()
            .next()
            .expect("checked, is not empty")
            .is_whitespace()
        {
            //no label
            None
        } else {
            let tmp_label = parts.remove(0);
            let mut label_storage = [0_u8; 6];
            label_storage.copy_from_slice(&tmp_label.as_bytes()[..6]);
            Some(label_storage)
        };

        let Some(instruction) = parts.first() else {
            return Ok(Some(Self {
                label,
                data: LineType::Empty,
            }));
        };
        let operand = parts.get(1);
        let directive_opt = Directive::try_parse(instruction, label, operand.copied())?;
        if let Some(directive) = directive_opt {
            return Ok(Some(Self {
                label,
                data: LineType::Directive(directive),
            }));
        }

        let is_extended = instruction.starts_with('+');
        let to_parse = if is_extended {
            instruction.get(1..).expect("+ is 1 byte")
        } else {
            instruction
        };

        let Ok(instr) = Instruction::try_from(to_parse) else {
            return Err(format!("Invalid code {}", instruction));
        };

        todo!()
    }
}
