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
            "WRD" => Ok(Instruction::Wd),
            _ => Err(()),
        }
    }
}

impl Instruction {
    pub fn to_opcode(&self) -> u8 {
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
            _ => todo!(),
        }
    }
}
