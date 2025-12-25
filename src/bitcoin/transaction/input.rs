use {
    super::{TransactionError, Tx, tx_fetcher::TxFetcher},
    crate::bitcoin::Script,
    hex::encode,
    std::io::Read,
};

#[derive(Debug, Clone)]
pub struct Input {
    prev_tx_id: [u8; 32],
    prev_index: u32,
    script_sig: Script,
    sequence: u32,
}

impl Input {
    pub fn parse<R: Read>(reader: &mut R) -> Result<Self, TransactionError> {
        let mut prev_tx_id = [0u8; 32];
        reader.read_exact(&mut prev_tx_id)?;
        prev_tx_id.reverse();

        let mut prev_index_bytes = [0u8; 4];
        reader.read_exact(&mut prev_index_bytes)?;
        let prev_index = u32::from_le_bytes(prev_index_bytes);

        let script_sig = Script::parse(reader)?;

        let mut sequence_bytes = [0u8; 4];
        reader.read_exact(&mut sequence_bytes)?;
        let sequence = u32::from_le_bytes(sequence_bytes);

        Ok(Self {
            prev_tx_id,
            prev_index,
            script_sig,
            sequence,
        })
    }

    pub fn serialise(&self) -> Vec<u8> {
        let script_sig_bytes = self.script_sig.serialize();
        let mut result = Vec::with_capacity(40 + script_sig_bytes.len());
        let mut prev_tx_bytes = self.prev_tx_id;
        prev_tx_bytes.reverse();

        result.extend_from_slice(&prev_tx_bytes);
        result.extend_from_slice(&self.prev_index.to_le_bytes());
        result.extend_from_slice(&script_sig_bytes);
        result.extend_from_slice(&self.sequence.to_le_bytes());

        result
    }

    fn fetch_transaction(&self, testnet: bool) -> Result<Tx, TransactionError> {
        TxFetcher::fetch(encode(self.prev_tx_id), testnet, false)
    }

    pub fn value(&self, testnet: bool) -> Result<u64, TransactionError> {
        let tx = self.fetch_transaction(testnet)?;
        Ok(tx.outputs()[self.prev_index as usize].amt())
    }

    pub fn script_pubkey(&self, testnet: bool) -> Result<Script, TransactionError> {
        let tx = self.fetch_transaction(testnet)?;
        Ok(tx.outputs()[self.prev_index as usize]
            .script_pubkey()
            .clone())
    }

    #[inline]
    pub fn prev_tx_id(&self) -> &[u8; 32] {
        &self.prev_tx_id
    }

    #[inline]
    pub fn prev_index(&self) -> u32 {
        self.prev_index
    }

    #[inline]
    pub fn script_sig(&self) -> &Script {
        &self.script_sig
    }

    #[inline]
    pub fn sequence(&self) -> u32 {
        self.sequence
    }
}
