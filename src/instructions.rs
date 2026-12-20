use std::collections::HashMap;

use crate::{directives::parse_int, label::Label, lines::Instruction34Options};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    Add,
    Addf,
    Addr,
    And,
    Clear,
    Comp,
    Compf,
    Compr,
    Div,
    Divf,
    Divr,
    Fix,
    Float,
    Hio,
    J,
    Jeq,
    Jgt,
    Jlt,
    Jsub,
    Lda,
    Ldb,
    Ldch,
    Ldf,
    Ldl,
    Lds,
    Ldt,
    Ldx,
    Lps,
    Mul,
    Mulf,
    Mulr,
    Norm,
    Or,
    Rd,
    Rmo,
    Rsub,
    Shiftl,
    Shiftr,
    Sio,
    Ssk,
    Sta,
    Stb,
    Stch,
    Stf,
    Sti,
    Stl,
    Sts,
    Stsw,
    Stt,
    Stx,
    Sub,
    Subf,
    Subr,
    Svc,
    Td,
    Tio,
    Tix,
    Tixr,
    Wd,
}

pub enum InstrFormat {
    One,
    Two,
    ThreeFour,
}

impl TryFrom<&str> for Instruction {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.to_uppercase().as_str() {
            "ADD" => Ok(Instruction::Add),
            "ADDF" => Ok(Instruction::Addf),
            "ADDR" => Ok(Instruction::Addr),
            "AND" => Ok(Instruction::And),
            "CLEAR" => Ok(Instruction::Clear),
            "COMP" => Ok(Instruction::Comp),
            "COMPF" => Ok(Instruction::Compf),
            "COMPR" => Ok(Instruction::Compr),
            "DIV" => Ok(Instruction::Div),
            "DIVF" => Ok(Instruction::Divf),
            "DIVR" => Ok(Instruction::Divr),
            "FIX" => Ok(Instruction::Fix),
            "FLOAT" => Ok(Instruction::Float),
            "HIO" => Ok(Instruction::Hio),
            "J" => Ok(Instruction::J),
            "JEQ" => Ok(Instruction::Jeq),
            "JGT" => Ok(Instruction::Jgt),
            "JLT" => Ok(Instruction::Jlt),
            "JSUB" => Ok(Instruction::Jsub),
            "LDA" => Ok(Instruction::Lda),
            "LDB" => Ok(Instruction::Ldb),
            "LDCH" => Ok(Instruction::Ldch),
            "LDF" => Ok(Instruction::Ldf),
            "LDL" => Ok(Instruction::Ldl),
            "LDS" => Ok(Instruction::Lds),
            "LDT" => Ok(Instruction::Ldt),
            "LDX" => Ok(Instruction::Ldx),
            "LPS" => Ok(Instruction::Lps),
            "MUL" => Ok(Instruction::Mul),
            "MULF" => Ok(Instruction::Mulf),
            "MULR" => Ok(Instruction::Mulr),
            "NORM" => Ok(Instruction::Norm),
            "OR" => Ok(Instruction::Or),
            "RD" => Ok(Instruction::Rd),
            "RMO" => Ok(Instruction::Rmo),
            "RSUB" => Ok(Instruction::Rsub),
            "SHIFTL" => Ok(Instruction::Shiftl),
            "SHIFTR" => Ok(Instruction::Shiftr),
            "SIO" => Ok(Instruction::Sio),
            "SSK" => Ok(Instruction::Ssk),
            "STA" => Ok(Instruction::Sta),
            "STB" => Ok(Instruction::Stb),
            "STCH" => Ok(Instruction::Stch),
            "STF" => Ok(Instruction::Stf),
            "STI" => Ok(Instruction::Sti),
            "STL" => Ok(Instruction::Stl),
            "STS" => Ok(Instruction::Sts),
            "STSW" => Ok(Instruction::Stsw),
            "STT" => Ok(Instruction::Stt),
            "STX" => Ok(Instruction::Stx),
            "SUB" => Ok(Instruction::Sub),
            "SUBF" => Ok(Instruction::Subf),
            "SUBR" => Ok(Instruction::Subr),
            "SVC" => Ok(Instruction::Svc),
            "TD" => Ok(Instruction::Td),
            "TIO" => Ok(Instruction::Tio),
            "TIX" => Ok(Instruction::Tix),
            "TIXR" => Ok(Instruction::Tixr),
            "WD" => Ok(Instruction::Wd),
            _ => Err(()),
        }
    }
}

impl Instruction {
    pub fn to_opcode(self) -> u8 {
        match self {
            Instruction::Add => 0x18,
            Instruction::Addf => 0x58,
            Instruction::Addr => 0x90,
            Instruction::And => 0x40,
            Instruction::Clear => 0xB4,
            Instruction::Comp => 0x28,
            Instruction::Compf => 0x88,
            Instruction::Compr => 0xA0,
            Instruction::Div => 0x24,
            Instruction::Divf => 0x64,
            Instruction::Divr => 0x9C,
            Instruction::Fix => 0xC4,
            Instruction::Float => 0xC0,
            Instruction::Hio => 0xF4,
            Instruction::J => 0x3C,
            Instruction::Jeq => 0x30,
            Instruction::Jgt => 0x34,
            Instruction::Jlt => 0x38,
            Instruction::Jsub => 0x48,
            Instruction::Lda => 0x00,
            Instruction::Ldb => 0x68,
            Instruction::Ldch => 0x50,
            Instruction::Ldf => 0x70,
            Instruction::Ldl => 0x08,
            Instruction::Lds => 0x6C,
            Instruction::Ldt => 0x74,
            Instruction::Ldx => 0x04,
            Instruction::Lps => 0xD8,
            Instruction::Mul => 0x20,
            Instruction::Mulf => 0x60,
            Instruction::Mulr => 0x98,
            Instruction::Norm => 0xC8,
            Instruction::Or => 0x44,
            Instruction::Rd => 0xD8,
            Instruction::Rmo => 0xAC,
            Instruction::Rsub => 0x4C,
            Instruction::Shiftl => 0xA4,
            Instruction::Shiftr => 0xA8,
            Instruction::Sio => 0xF0,
            Instruction::Ssk => 0xEC,
            Instruction::Sta => 0x0C,
            Instruction::Stb => 0x78,
            Instruction::Stch => 0x54,
            Instruction::Stf => 0x80,
            Instruction::Sti => 0xD4,
            Instruction::Stl => 0x14,
            Instruction::Sts => 0x7C,
            Instruction::Stsw => 0xE8,
            Instruction::Stt => 0x84,
            Instruction::Stx => 0x10,
            Instruction::Sub => 0x1C,
            Instruction::Subf => 0x5C,
            Instruction::Subr => 0x94,
            Instruction::Svc => 0xB0,
            Instruction::Td => 0xE0,
            Instruction::Tio => 0xF8,
            Instruction::Tix => 0x2C,
            Instruction::Tixr => 0xB8,
            Instruction::Wd => 0xDC,
        }
    }

    pub fn get_format(&self) -> InstrFormat {
        match self {
            Self::Add
            | Self::Addf
            | Self::And
            | Self::Comp
            | Self::Compf
            | Self::Div
            | Self::Divf
            | Self::J
            | Self::Jeq
            | Self::Jgt
            | Self::Jlt
            | Self::Jsub
            | Self::Lda
            | Self::Ldb
            | Self::Ldch
            | Self::Ldf
            | Self::Ldl
            | Self::Lds
            | Self::Ldt
            | Self::Ldx
            | Self::Lps
            | Self::Mul
            | Self::Mulf
            | Self::Or
            | Self::Rd
            | Self::Rsub
            | Self::Ssk
            | Self::Sta
            | Self::Stb
            | Self::Stch
            | Self::Stf
            | Self::Sti
            | Self::Stl
            | Self::Sts
            | Self::Stsw
            | Self::Stt
            | Self::Stx
            | Self::Sub
            | Self::Subf
            | Self::Td
            | Self::Tix
            | Self::Wd => InstrFormat::ThreeFour,
            Self::Addr
            | Self::Clear
            | Self::Compr
            | Self::Divr
            | Self::Mulr
            | Self::Rmo
            | Self::Shiftl
            | Self::Shiftr
            | Self::Subr
            | Self::Svc
            | Self::Tixr => InstrFormat::Two,
            Self::Fix | Self::Float | Self::Hio | Self::Norm | Self::Sio | Self::Tio => {
                InstrFormat::One
            }
        }
    }

    pub fn parse_2_operand(instruction: Self, operand: &str) -> Result<(u32, u32), String> {
        const REG_IDS: &[&str] = &["A", "X", "L", "B", "S", "T", "F", "", "PC", "SW"];
        let second_decremented = instruction == Self::Shiftl || instruction == Self::Shiftr;
        let no_second_arg =
            instruction == Self::Clear || instruction == Self::Svc || instruction == Self::Tixr;
        let mut parts = operand.split(',');
        let first = parts.next().ok_or_else(|| {
            format!(
                "Instruction {} requires an operand",
                instruction.to_opcode()
            )
        })?;
        if first.is_empty() {
            return Err(format!(
                "Instruction {} requires an operand",
                instruction.to_opcode()
            ));
        }
        let first: u32 = if let Some(id) = REG_IDS.iter().position(|a| first == *a) {
            id as u32
        } else {
            first.trim().parse().map_err(|_| {
                format!(
                    "Instruction {} requires a first operand to be a number, got: {}",
                    instruction.to_opcode(),
                    first
                )
            })?
        };

        let second = parts.next();
        let second = match (second, no_second_arg) {
            (Some(_), true) => {
                return Err(format!(
                    "Instruction {} does not take a second operand: {}",
                    instruction.to_opcode(),
                    operand
                ));
            }
            (Some(s), false) => {
                if s.is_empty() {
                    return Err(format!(
                        "Instruction {} requires a second operand: {}",
                        instruction.to_opcode(),
                        operand
                    ));
                }
                let val: u32 = if let Some(id) = REG_IDS.iter().position(|a| s == *a) {
                    id as u32
                } else {
                    s.trim().parse().map_err(|_| {
                        format!(
                            "Instruction {} requires a second operand to be a number, got: {}",
                            instruction.to_opcode(),
                            s
                        )
                    })?
                };
                if second_decremented {
                    val.checked_sub(1).ok_or_else(|| {
                        format!(
                            "Instruction {} requires a second operand to be greater than 0, got: {}",
                            instruction.to_opcode(),
                            s
                        )
                    })?
                } else {
                    val
                }
            }
            (None, true) => 0,
            (None, false) => {
                return Err(format!(
                    "Instruction {} requires a second operand: {}",
                    instruction.to_opcode(),
                    operand
                ));
            }
        };

        Ok((first, second))
    }

    pub fn parse_34_operand(operand: &str, extended: bool) -> Result<Instruction34Options, String> {
        let is_immediate = operand.starts_with('#');
        let is_indirect = operand.starts_with('@');
        let is_x_bit = operand.ends_with(",X");
        let operand = operand.trim_start_matches('#').trim_start_matches('@');
        let operand = operand.trim_end_matches(",X");
        Ok(Instruction34Options {
            immediate: is_immediate,
            x_bit: is_x_bit,
            indirect: is_indirect,
            extended,
            target: operand.to_string(),
        })
    }

    pub fn into_binary_1(instr: Instruction) -> Box<[u8]> {
        Box::new([instr.to_opcode()])
    }

    pub fn into_binary_2(instr: Instruction, reg1: u32, reg2: u32) -> Result<Box<[u8]>, String> {
        if reg1 >= 16 {
            return Err(format!(
                "Instruction {} requires first register to be between 0 and 15, got: {}",
                instr.to_opcode(),
                reg1
            ));
        }
        if reg2 >= 16 {
            return Err(format!(
                "Instruction {} requires second register to be between 0 and 15, got: {}",
                instr.to_opcode(),
                reg2
            ));
        }
        let opcode = instr.to_opcode();
        let byte1 = opcode;
        let byte2 = ((reg1 & 0x0F) << 4) | (reg2 & 0x0F);
        Ok(Box::new([byte1, byte2 as u8]))
    }

    pub fn into_binary_34(
        instr: Instruction,
        opts: &Instruction34Options,
        address: u32,
        labels: &HashMap<Label, u32>,
        base_address: Option<u32>,
    ) -> Result<Box<[u8]>, String> {
        if opts.indirect && opts.immediate {
            return Err(format!(
                "Instruction {} cannot be both indirect and immediate",
                instr.to_opcode()
            ));
        }
        let mut opcode = instr.to_opcode();
        let mut byte2 = 0_u8;
        opcode |= if opts.indirect { 0x02 } else { 0x00 };
        opcode |= if opts.immediate { 0x01 } else { 0x00 };
        byte2 |= if opts.x_bit { 0x80 } else { 0x00 };
        byte2 |= if opts.extended { 0x10 } else { 0x00 };

        let absolute_result = (into_binary_absolute(opts, labels), 0);
        let pc_relative_result = (into_binary_pc_relative(opts, labels, address), 1);
        let base_result = (into_binary_base_relative(opts, labels, base_address), 2);
        let order = if opts.immediate {
            [absolute_result, pc_relative_result, base_result]
        } else {
            [pc_relative_result, base_result, absolute_result]
        };
        let mut target_address = None;
        for (res, relative) in order {
            if let Some(addr) = res {
                target_address = Some(addr);
                if relative == 1 {
                    byte2 |= 0x20;
                    if opcode & 0x3 == 0 {
                        //change from SIC to SIC/XE
                        opcode |= 0x03;
                    }
                }
                if relative == 2 {
                    byte2 |= 0x40;
                }
                break;
            }
        }
        let target_address = target_address.ok_or_else(|| {
            format!(
                "Instruction {} has an invalid target address: {}",
                instr.to_opcode(),
                opts.target
            )
        })?;

        if opts.extended {
            let byte2_low = (target_address >> 16) as u8 & 0x0F;
            let byte3_high = (target_address >> 8) as u8;
            let byte4 = target_address as u8;
            byte2 |= byte2_low;
            let byte3 = byte3_high;
            Ok(Box::new([opcode, byte2, byte3, byte4]))
        } else {
            let byte2_low = (target_address >> 8) as u8 & 0x0F;
            let byte3 = target_address as u8;
            byte2 |= byte2_low;
            Ok(Box::new([opcode, byte2, byte3]))
        }
    }
}

fn into_binary_absolute(opts: &Instruction34Options, labels: &HashMap<Label, u32>) -> Option<u32> {
    let operand = opts.target.as_str();
    let target_address = if let Ok(label) = Label::from_str(operand)
        && labels.contains_key(&label)
    {
        labels[&label]
    } else {
        let (val, chars_taken) = parse_int(operand);
        if chars_taken != operand.len() {
            return None;
        }
        val
    };

    //bit cast to i32
    let signed_target = target_address as i32;
    let short_illegal = !opts.extended && !(-0x800..=0xFFF).contains(&signed_target);
    let long_illegal = opts.extended && !(-0x80000..=0xFFFFF).contains(&signed_target);
    if short_illegal || long_illegal {
        //invalid number
        return None;
    }
    Some(target_address)
}

fn into_binary_pc_relative(
    opts: &Instruction34Options,
    labels: &HashMap<Label, u32>,
    current_address: u32,
) -> Option<u32> {
    let operand = opts.target.as_str();
    let target_address = if let Ok(label) = Label::from_str(operand)
        && labels.contains_key(&label)
    {
        labels[&label]
    } else {
        let (val, chars_taken) = parse_int(operand);
        if chars_taken != operand.len() {
            return None;
        }
        val
    };

    //bit cast to i32
    let signed_target = target_address as i32;
    let signed_current = current_address as i32;
    let offset = signed_target - signed_current;

    let short_illegal = !opts.extended && !(-0x800..=0x7FF).contains(&offset);
    let long_illegal = opts.extended && !(-0x80000..=0x7FFFF).contains(&offset);
    if short_illegal || long_illegal {
        //invalid number
        return None;
    }
    Some((offset - 3) as u32) //for some reason everything is offset??
}

fn into_binary_base_relative(
    opts: &Instruction34Options,
    labels: &HashMap<Label, u32>,
    base_address: Option<u32>,
) -> Option<u32> {
    let base_address = base_address?;
    let operand = opts.target.as_str();
    let target_address = if let Ok(label) = Label::from_str(operand)
        && labels.contains_key(&label)
    {
        labels[&label]
    } else {
        let (val, chars_taken) = parse_int(operand);
        if chars_taken != operand.len() {
            return None;
        }
        val
    };

    //bit cast to i32
    let signed_target = target_address as i32;
    let signed_base = base_address as i32;
    let offset = signed_target - signed_base;

    let short_illegal = !opts.extended && !(-0x800..=0x7FF).contains(&offset);
    let long_illegal = opts.extended && !(-0x80000..=0x7FFFF).contains(&offset);
    if short_illegal || long_illegal {
        //invalid number
        return None;
    }
    Some((offset) as u32)
}
