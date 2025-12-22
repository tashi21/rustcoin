use {super::TransactionError, crate::bitcoin::Script, std::io::Read};

#[derive(Debug, Clone)]
pub struct Output {
    amt: u64,
    script_pubkey: Script,
}

impl Output {
    pub fn parse<R: Read>(reader: &mut R) -> Result<Self, TransactionError> {
        let mut amt_bytes = [0u8; 8];
        reader.read_exact(&mut amt_bytes)?;
        let amt = u64::from_le_bytes(amt_bytes);

        let script_pubkey = Script::parse(reader)?;

        Ok(Self { amt, script_pubkey })
    }

    pub fn serialise(&self) -> Vec<u8> {
        let script_bytes = self.script_pubkey.serialize();
        let mut result = Vec::with_capacity(8 + script_bytes.len());

        result.extend_from_slice(&self.amt.to_le_bytes());
        result.extend_from_slice(&script_bytes);

        result
    }

    #[inline]
    pub fn amt(&self) -> u64 {
        self.amt
    }

    #[inline]
    pub fn script_pubkey(&self) -> &Script {
        &self.script_pubkey
    }
}
