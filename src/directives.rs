use crate::{label::Label, lines::LineType};

pub enum Directive {
    Start(Label, u32),
    End(u32),
    Csect(Label),
    Extdef(Vec<Label>),
    Extref(Vec<Label>),
    Byte(String),
    Word(String),
    Float(String),
    Res(u32),
    Equ(String),
    Org(u32),
    LtOrg,
}

impl TryFrom<Directive> for LineType {
    type Error = ();

    fn try_from(dir: Directive) -> Result<Self, Self::Error> {
        match dir {
            Directive::Byte(str) => todo!(),
            Directive::Word(str) => todo!(),
            Directive::Float(str) => todo!(),
            Directive::Res(num) => Ok(LineType::ResBytes(num)),
            _ => Err(()),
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
             a require"cmpa rea require"cmp.utils.feedkeys".run(915)
             quire"cmp.utils.feedkeys".run(913)
             .utils.feedkeys".run(911)
             label.ok_or("Missing label")?,
                parse_int(operand.ok_or("Missing an operand")?),
            ))),
            "end" => Ok(Some(Self::End(parse_int(
                operand.ok_or("Missing na operand")?,
            )))),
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
                        tmp_storage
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
                        tmp_storage
                    })
                    .collect::<Vec<Label>>();
                Ok(Some(Self::Extref(labels)))
            }
            _ => Ok(None), //don't error, might not be a directive
        }
    }
}

fn parse_int(data: &str) -> u32 {
    let upper = data.to_uppercase();
    let mut radix = 10;
    let mut start = 0;
    if upper.starts_with("0X") {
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

    let mut result = 0;

    for chr in chars {
        let Some(index) = digits.find(chr) else {
            return result;
        };

        result *= radix;
        result += index as u32;
    }

    result
}
