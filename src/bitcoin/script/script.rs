use {
    super::error::ScriptResult,
    crate::bitcoin::{
        script::error::ScriptError,
        utils::{encode_varint, read_varint},
    },
    std::{io::Read, ops::Add},
};

#[derive(Debug, Clone)]
pub enum Command {
    OpCode(u8),
    Element(Vec<u8>),
}

#[derive(Debug, Clone)]
pub struct Script {
    commands: Vec<Command>,
}

impl Script {
    pub fn parse<R: Read>(reader: &mut R) -> ScriptResult<Self> {
        let script_length = read_varint(reader)? as usize;
        let mut commands = Vec::new();
        let mut count = 0_usize;

        while count < script_length {
            let mut buf = [0u8; 1];
            reader.read_exact(&mut buf)?;
            let current_byte = buf[0];
            count += 1;

            match current_byte {
                1..=75 => {
                    let n = current_byte as usize;
                    let mut data = vec![0u8; n];
                    reader.read_exact(&mut data)?;

                    commands.push(Command::Element(data));
                    count += n;
                }
                76 => {
                    let mut data_len = [0u8; 1];
                    reader.read_exact(&mut data_len)?;
                    let data_len = data_len[0] as usize;

                    let mut data = vec![0u8; data_len];
                    reader.read_exact(&mut data)?;

                    commands.push(Command::Element(data));
                    count += 1 + data_len;
                }
                77 => {
                    let mut data_len = [0u8; 2];
                    reader.read_exact(&mut data_len)?;
                    let data_len = u16::from_le_bytes(data_len) as usize;

                    let mut data = vec![0u8; data_len];
                    reader.read_exact(&mut data)?;

                    commands.push(Command::Element(data));
                    count += 2 + data_len;
                }
                78 => {
                    let mut data_len = [0u8; 4];
                    reader.read_exact(&mut data_len)?;
                    let data_len = u32::from_le_bytes(data_len) as usize;

                    let mut data = vec![0u8; data_len];
                    reader.read_exact(&mut data)?;

                    commands.push(Command::Element(data));
                    count += 4 + data_len;
                }
                101 | 102 | 126..=129 | 131..=134 | 141 | 142 | 149..=153 => {
                    return Err(ScriptError::DisabledOpCode(current_byte));
                }
                op => commands.push(Command::OpCode(op)),
            }
        }

        if count != script_length {
            return Err(ScriptError::ParseFailed {
                exp: script_length,
                got: count,
            });
        }

        Ok(Self { commands })
    }

    pub fn raw_serialize(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.commands.len() * 2);

        for cmd in &self.commands {
            match cmd {
                Command::OpCode(op) => out.push(*op),
                Command::Element(data) => {
                    let len = data.len();
                    match len {
                        0..=75 => out.push(len as u8),
                        76..0x100 => {
                            out.push(76);
                            out.push(len as u8);
                        }
                        0x100..=520 => {
                            out.push(77);
                            let len_le = (len as u16).to_le_bytes();
                            out.extend_from_slice(&len_le);
                        }
                        _ => unreachable!(),
                    }

                    out.extend_from_slice(data);
                }
            }
        }

        out
    }

    pub fn serialize(&self) -> Vec<u8> {
        let raw = self.raw_serialize();
        let mut result = encode_varint(raw.len() as u64);
        result.extend_from_slice(&raw);
        result
    }

    #[inline]
    pub fn commands(&self) -> &Vec<Command> {
        &self.commands
    }
}

impl Add for Script {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        let mut commands = Vec::with_capacity(self.commands.len() + other.commands.len());
        commands.extend(self.commands);
        commands.extend(other.commands);
        Self { commands }
    }
}
