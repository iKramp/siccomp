use std::collections::HashMap;

use crate::{
    label::Label,
    lines::{Line, LineType},
};
use regex::Regex;

#[derive(Debug, Clone)]
pub enum Directive {
    Start(Label, u32),
    End(u32),
    Csect(Label),
    Extdef(Vec<Label>),
    Extref(Vec<Label>),
    Byte(Box<[u8]>),  //handled
    Word(u32),        //handled
    WordLabel(Label), //handled
    Float(f64),       //handled
    Res(u32),
    Base(String),
    NoBase,
    Equ(Label, u32),
    Org(u32),
    LtOrg,
}

impl Directive {
    pub fn into_line(dir: Self, labels: &HashMap<Label, u32>) -> Result<LineType, String> {
        match dir {
            Directive::Byte(bytes) => Ok(LineType::InitBytes(bytes)),
            Directive::Word(num) => {
                let bytes = num.to_be_bytes();
                let mut storage = [0_u8; 3];
                storage.copy_from_slice(&bytes[1..4]);
                Ok(LineType::InitBytes(Box::new(storage)))
            }
            Directive::Float(num) => {
                let bytes = num.to_be_bytes();
                let mut storage = [0_u8; 6];
                storage.copy_from_slice(&bytes[..7]); //cut off last 2 bytes
                Ok(LineType::InitBytes(Box::new(storage)))
            }
            Directive::WordLabel(label) => {
                let Some(value) = labels.get(&label) else {
                    return Err(format!("Label {} not found", label));
                };
                Ok(LineType::InitBytes(Box::new(value.to_be_bytes())))
            }
            Directive::Res(num) => Ok(LineType::ResBytes(num)),
            _ => Ok(LineType::Empty),
        }
    }

    pub fn is_literal(&self) -> bool {
        matches!(
            self,
            Directive::Byte(_)
                | Directive::Word(_)
                | Directive::Float(_)
                | Directive::WordLabel(_)
                | Directive::Res(_)
        )
    }

    pub fn num_bytes(&self) -> u32 {
        match self {
            Directive::Byte(_) => 1,
            Directive::Word(_) | Directive::WordLabel(_) => 3,
            Directive::Float(_) => 6,
            Directive::Res(num) => *num,
            _ => 0,
        }
    }
}

impl Directive {
    pub fn try_parse(
        directive: &str,
        label: Option<Label>,
        operand: Option<&str>,
    ) -> Result<Option<Self>, String> {
        let directive = directive.to_lowercase();
        match directive.as_str() {
            "start" => Ok(Some(Self::Start(
                label.ok_or("Missing label")?,
                parse_int(operand.ok_or("Missing an operand")?).0,
            ))),
            "end" => Ok(Some(Self::End(
                parse_int(operand.ok_or("Missing na operand")?).0,
            ))),
            "csect" => Ok(Some(Self::Csect(label.ok_or("missing_label")?))),
            "extdef" => {
                let labels = operand
                    .ok_or("Missing an operand")?
                    .split(',')
                    .map(|lb| {
                        let lb = lb.as_bytes();
                        let mut tmp_storage = [0_u8; 6];
                        let len = 6.min(lb.len());
                        tmp_storage[..len].clone_from_slice(&lb[..len]);
                        Label::from_bytes(tmp_storage)
                    })
                    .collect::<Vec<Label>>();
                Ok(Some(Self::Extdef(labels)))
            }
            "extref" => {
                let labels = operand
                    .ok_or("Missing an operand")?
                    .split(',')
                    .map(|lb| {
                        let lb = lb.as_bytes();
                        let mut tmp_storage = [0_u8; 6];
                        let len = 6.min(lb.len());
                        tmp_storage[..len].clone_from_slice(&lb[..len]);
                        Label::from_bytes(tmp_storage)
                    })
                    .collect::<Vec<Label>>();
                Ok(Some(Self::Extref(labels)))
            }
            "byte" => {
                //hex: X'??' (1 to 2 hex digits)
                //string: C'?...'
                //Binary: B'????????' (1 to 8 bits)
                //else decimal digit, 0-255
                let operand = operand.ok_or("Missing an operand")?;
                let hex_re = Regex::new(r"^X'([0-9A-Fa-f]{1,2})'$").unwrap();
                let bin_re = Regex::new(r"^B'([01]+)'$").unwrap();
                let char_re = Regex::new(r"^C'(.+)'$").unwrap();
                if let Some(caps) = hex_re.captures(operand) {
                    let hex_str = &caps[1];
                    let value = u8::from_str_radix(hex_str, 16)
                        .map_err(|_| format!("Invalid hex value: {}", hex_str))?;
                    Ok(Some(Self::Byte(Box::new([value]))))
                } else if let Some(caps) = bin_re.captures(operand) {
                    let bin_str = &caps[1];
                    let value = u8::from_str_radix(bin_str, 2)
                        .map_err(|_| format!("Invalid binary value: {}", bin_str))?;
                    Ok(Some(Self::Byte(Box::new([value]))))
                } else if let Some(caps) = char_re.captures(operand) {
                    let char_str = &caps[1];
                    let bytes = char_str.as_bytes();
                    if bytes.len() > 1 {
                        return Err(format!("String too long for BYTE directive: {}", char_str));
                    }
                    Ok(Some(Self::Byte(Box::new([bytes[0]]))))
                } else {
                    let value = parse_int(operand).0;
                    if value > 255 {
                        return Err(format!("Value out of range for BYTE directive: {}", value));
                    }
                    Ok(Some(Self::Byte(Box::new([value as u8]))))
                }
            }
            "word" => {
                //Decimal, digit from 0 to 2^24-1
                //Hex: X'??????' (1 to 6 hex digits)
                //Label: up to 6 chars, alphanumeric, starting with alpha
                let operand = operand.ok_or("Missing an operand")?;
                let hex_re = Regex::new(r"^X'([0-9A-Fa-f]{1,6})'$").unwrap();
                let label_re = Regex::new(r"^[A-Za-z][A-Za-z0-9]{0,5}$").unwrap();
                if let Some(caps) = hex_re.captures(operand) {
                    let hex_str = &caps[1];
                    let value = u32::from_str_radix(hex_str, 16)
                        .map_err(|_| format!("Invalid hex value: {}", hex_str))?;
                    Ok(Some(Self::Word(value)))
                } else if label_re.is_match(operand) {
                    let mut label_storage = [0_u8; 6];
                    label_storage.copy_from_slice(&operand.as_bytes()[..6]);
                    Ok(Some(Self::WordLabel(Label::from_bytes(label_storage))))
                } else {
                    let value = parse_int(operand).0;
                    if value > 0xFFFFFF {
                        return Err(format!("Value out of range for WORD directive: {}", value));
                    }
                    Ok(Some(Self::Word(value)))
                }
            }
            "float" => {
                //decimal, DDD.DDD (not set number of digits, round to nearest. Format stored is 48
                //bit. Same format as 64 bit double, but last 16 bits are truncated.
                //Hex: X'????????????' (1 to 12 hex digits)
                let operand = operand.ok_or("Missing an operand")?;
                let hex_re = Regex::new(r"^X'([0-9A-Fa-f]{1,12})'$").unwrap();
                if let Some(caps) = hex_re.captures(operand) {
                    let hex_str = &caps[1];
                    let value = u64::from_str_radix(hex_str, 16)
                        .map_err(|_| format!("Invalid hex value: {}", hex_str))?;
                    let truncated_value = value >> 16; // Truncate last 16 bits
                    let float_value = f64::from_bits(truncated_value);
                    Ok(Some(Self::Float(float_value)))
                } else {
                    let value = operand
                        .parse::<f64>()
                        .map_err(|_| format!("Invalid float value: {}", operand))?;
                    Ok(Some(Self::Float(value)))
                }
            }
            "resb" => {
                let operand = operand.ok_or("Missing an operand")?;
                let value = parse_int(operand).0;
                Ok(Some(Self::Res(value)))
            }
            "resw" => {
                let operand = operand.ok_or("Missing an operand")?;
                let value = parse_int(operand).0;
                Ok(Some(Self::Res(value * 3)))
            }
            "resf" => {
                let operand = operand.ok_or("Missing an operand")?;
                let value = parse_int(operand).0;
                Ok(Some(Self::Res(value * 6)))
            }
            "base" => {
                let operand = operand.ok_or("Missing an operand")?;
                Ok(Some(Self::Base(operand.to_string())))
            }
            "nobase" => Ok(Some(Self::NoBase)),
            "equ" => {
                //decimal or hexadecimal, same as WORD. Label must be present.
                let label = label.ok_or("Missing label")?;
                let operand = operand.ok_or("Missing an operand")?;
                let value = parse_int(operand).0;
                Ok(Some(Self::Equ(label, value)))
            }
            "org" => {
                let operand = operand.ok_or("Missing an operand")?;
                let value = parse_int(operand).0;
                Ok(Some(Self::Org(value)))
            }
            "ltorg" => Ok(Some(Self::LtOrg)),
            _ => Ok(None), //don't error, might not be a directive
        }
    }
}

//number, num taken chars
pub fn parse_int(data: &str) -> (u32, usize) {
    let upper = data.to_uppercase();
    let mut radix = 10;
    let mut start = 0;
    let mut is_negative = false;
    let mut chars_taken;

    if upper.starts_with("-") {
        is_negative = true;
        if upper.starts_with("-0X") {
            radix = 16;
            start = 3;
        } else if upper.starts_with("-0B") {
            radix = 2;
            start = 3;
        } else if upper.starts_with("-0O") {
            radix = 8;
            start = 3;
        } else {
            start = 1;
        }
    } else if upper.starts_with("0X") {
        radix = 16;
        start = 2;
    } else if upper.starts_with("0B") {
        radix = 2;
        start = 2;
    } else if upper.starts_with("0O") {
        radix = 8;
        start = 2;
    }

    let digits = "0123456789ABCDEF";
    let chars = data.chars().skip(start);
    chars_taken = start;

    let mut result = 0;

    for chr in chars {
        let Some(index) = digits.find(chr) else {
            break;
        };

        chars_taken += 1;

        result *= radix;
        result += index as u32;
    }

    if is_negative {
        (result.wrapping_sub(0), chars_taken)
    } else {
        (result, chars_taken)
    }
}

pub fn handle_ltorg(lines: &mut Vec<Line>) -> Result<(), String> {
    //find ltorgs
    let ltorg_indices = lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| match &line.data {
            LineType::Directive(Directive::LtOrg) => Some(index),
            _ => None,
        })
        .collect::<Vec<_>>();
    if ltorg_indices.is_empty() {
        return Ok(());
    }
    if ltorg_indices.len() > 1 {
        return Err("Multiple LTORG directives found".to_string());
    }
    let ltorg_index = ltorg_indices[0];

    let mut part_of_literal = false;

    let literal_indices =
        lines[..ltorg_index]
            .iter()
            .enumerate()
            .rev()
            .filter_map(|(index, line)| {
                if line.is_literal() {
                    part_of_literal = true;
                    Some(index)
                } else if part_of_literal && line.is_label_only() {
                    //matches next literal
                    Some(index)
                } else {
                    part_of_literal = false;
                    None
                }
            });

    let literal_indices = literal_indices.collect::<Vec<_>>();
    if literal_indices.is_empty() {
        return Ok(());
    }

    let mut removed = Vec::with_capacity(literal_indices.len());
    for index in literal_indices {
        //indices are in reverse order, so removing like this is fine
        let line = lines.remove(index);
        removed.push(line);
    }

    let target_index = ltorg_index - removed.len() + 1;
    removed.reverse();
    lines.splice(target_index..target_index, removed);
    Ok(())
}
