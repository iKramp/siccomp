use crate::directives::Directive;
use crate::instructions::{InstrFormat, Instruction};
use crate::label::Label;

#[derive(Debug, Clone)]
pub struct Instruction34Options {
    pub extended: bool,
    pub target: String,
    pub immediate: bool,
    pub x_bit: bool,
    pub indirect: bool,
}

#[derive(Debug, Clone)]
pub enum LineType {
    Directive(Directive),
    Instruction1(Instruction),                        //instruction
    Instruction2(Instruction, (u32, u32)),            //instruction, operand
    Instruction34(Instruction, Instruction34Options), //instruction, operand
    InitBytes(Box<[u8]>),
    ResBytes(u32),
    Empty, //label only
}

#[derive(Debug, Clone)]
pub struct Line {
    pub line_number: usize,
    pub label: Option<Label>,
    pub data: LineType,
}

impl Line {
    pub fn parse_line(line_number: usize, line: &str) -> Result<Self, String> {
        if line.trim().starts_with('.') {
            //comment
            return Ok(Self {
                line_number,
                label: None,
                data: LineType::Empty,
            });
        }
        let mut parts = line.split_whitespace().collect::<Vec<_>>();
        if parts.is_empty() {
            return Ok(Self {
                line_number,
                label: None,
                data: LineType::Empty,
            });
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
            if tmp_label.len() > 6 {
                return Err(format!("Label {} is too long", tmp_label));
            }
            let mut label_storage = [0_u8; 6];
            let label_len = tmp_label.len();
            label_storage[..label_len].copy_from_slice(tmp_label.as_bytes());
            Some(Label::from_bytes(label_storage))
        };

        let Some(instruction) = parts.first() else {
            return Ok(Self {
                line_number,
                label,
                data: LineType::Empty,
            });
        };
        let operand = parts.get(1);
        let directive_opt = Directive::try_parse(instruction, label, operand.copied())?;
        if let Some(directive) = directive_opt {
            return Ok(Self {
                line_number,
                label,
                data: LineType::Directive(directive),
            });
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

        match instr.get_format() {
            InstrFormat::One => Ok(Self {
                line_number,
                label,
                data: LineType::Instruction1(instr),
            }),
            InstrFormat::Two => {
                let Some(operand) = operand else {
                    return Err(format!("Instruction {} requires an operand", instruction));
                };
                let parsed_operands = Instruction::parse_2_operand(instr, operand)?;
                Ok(Self {
                    line_number,
                    label,
                    data: LineType::Instruction2(instr, parsed_operands),
                })
            }
            InstrFormat::ThreeFour => {
                if instr == Instruction::Rsub {
                    //special case, no operand
                    return Ok(Self {
                        line_number,
                        label,
                        data: LineType::Instruction34(
                            instr,
                            Instruction34Options {
                                extended: false,
                                target: "0".to_string(),
                                immediate: false,
                                x_bit: false,
                                indirect: false,
                            },
                        ),
                    });
                }

                let Some(operand) = operand else {
                    return Err(format!("Instruction {} requires an operand", instruction));
                };
                let parsed_operands = Instruction::parse_34_operand(operand, is_extended)?;
                Ok(Self {
                    line_number,
                    label,
                    data: LineType::Instruction34(instr, parsed_operands),
                })
            }
        }
    }

    pub fn is_literal(&self) -> bool {
        match &self.data {
            LineType::Directive(dir) => dir.is_literal(),
            _ => false,
        }
    }

    pub fn is_label_only(&self) -> bool {
        matches!(self.data, LineType::Empty)
    }
}

impl LineType {
    pub fn num_bytes(&self) -> u32 {
        match self {
            LineType::Directive(dir) => dir.num_bytes(),
            LineType::Instruction1(_) => 1,
            LineType::Instruction2(_, _) => 2,
            LineType::Instruction34(_, opts) => {
                if opts.extended {
                    4
                } else {
                    3
                }
            }
            LineType::InitBytes(bytes) => bytes.len() as u32,
            LineType::ResBytes(size) => *size,
            LineType::Empty => 0,
        }
    }
}
