use {
    super::{Input, Output, TransactionError},
    crate::bitcoin::utils::{encode_varint, hash256, read_varint},
    hex::encode,
    std::io::Read,
};

#[derive(Debug, Clone)]
pub struct Tx {
    version: u32,
    inputs: Vec<Input>,
    outputs: Vec<Output>,
    locktime: u32,
    testnet: bool,
}

impl Tx {
    pub fn parse<R: Read>(reader: &mut R, testnet: bool) -> Result<Self, TransactionError> {
        let mut version_bytes = [0u8; 4];
        reader.read_exact(&mut version_bytes)?;
        let version = u32::from_le_bytes(version_bytes);

        let num_inputs = read_varint(reader)?;
        let mut inputs = Vec::with_capacity(num_inputs as usize);
        for _ in 0..num_inputs {
            let input = Input::parse(reader)?;
            inputs.push(input);
        }

        let num_outputs = read_varint(reader)?;
        let mut outputs = Vec::with_capacity(num_outputs as usize);
        for _ in 0..num_outputs {
            let output = Output::parse(reader)?;
            outputs.push(output);
        }

        let mut locktime_bytes = [0u8; 4];
        reader.read_exact(&mut locktime_bytes)?;
        let locktime = u32::from_le_bytes(locktime_bytes);

        Ok(Self {
            version,
            inputs,
            outputs,
            locktime,
            testnet,
        })
    }

    pub fn serialise(&self) -> Vec<u8> {
        let mut result = Vec::with_capacity(60);

        result.extend_from_slice(&self.version.to_le_bytes());

        result.extend_from_slice(&encode_varint(self.inputs.len() as u64));
        for input in &self.inputs {
            result.extend_from_slice(&input.serialise());
        }

        result.extend_from_slice(&encode_varint(self.outputs.len() as u64));
        for output in &self.outputs {
            result.extend_from_slice(&output.serialise());
        }

        result.extend_from_slice(&self.locktime.to_le_bytes());

        result
    }

    pub fn hash(&self) -> [u8; 32] {
        let mut hash = hash256(&self.serialise());
        hash.reverse();
        hash
    }

    pub fn id(&self) -> String {
        encode(self.hash())
    }

    pub(crate) fn set_locktime(&mut self, locktime: u32) {
        self.locktime = locktime;
    }

    #[inline]
    pub fn version(&self) -> u32 {
        self.version
    }

    #[inline]
    pub fn outputs(&self) -> &[Output] {
        &self.outputs
    }

    #[inline]
    pub fn inputs(&self) -> &[Input] {
        &self.inputs
    }

    #[inline]
    pub fn locktime(&self) -> u32 {
        self.locktime
    }

    #[inline]
    pub fn testnet(&self) -> bool {
        self.testnet
    }

    pub fn fee(&self) -> Result<u64, TransactionError> {
        let (mut input_sum, mut output_sum) = (0, 0);

        for tx_in in &self.inputs {
            input_sum += tx_in.value(self.testnet)?;
        }

        for tx_out in &self.outputs {
            output_sum += tx_out.amt();
        }

        Ok(input_sum - output_sum)
    }
}
