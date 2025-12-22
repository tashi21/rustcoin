use {
    super::{TransactionError, Tx},
    hex::decode,
    reqwest::blocking::get,
    std::{
        collections::HashMap,
        io::Cursor,
        sync::{Mutex, OnceLock},
    },
};

fn cache() -> &'static Mutex<HashMap<String, Tx>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Tx>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub struct TxFetcher;

impl TxFetcher {
    pub fn get_url(testnet: bool) -> &'static str {
        if testnet {
            "http://testnet.programmingbitcoin.com"
        } else {
            "http://mainnet.programmingbitcoin.com"
        }
    }

    pub fn fetch(tx_id: String, testnet: bool, fresh: bool) -> Result<Tx, TransactionError> {
        if !fresh
            && let Some(cached_tx) = cache()
                .lock()
                .map_err(|_| TransactionError::CachePoisoned)?
                .get(&tx_id)
        {
            Ok(cached_tx.clone())
        } else {
            let url = format!("{}/tx/{}.hex", Self::get_url(testnet), &tx_id);
            let text = get(&url)?.text()?;
            let raw = decode(text.trim())?;

            let tx = if raw.len() > 10 && raw[4] == 0 {
                let mut stripped = Vec::with_capacity(raw.len() - 2);
                stripped.extend_from_slice(&raw[..4]);
                stripped.extend_from_slice(&raw[6..]);

                let mut reader = Cursor::new(&stripped[..]);
                let mut tx = Tx::parse(&mut reader, testnet)?;

                let locktime_bytes: [u8; 4] = raw[raw.len() - 4..].try_into()?;
                tx.set_locktime(u32::from_le_bytes(locktime_bytes));
                tx
            } else {
                let mut cursor = Cursor::new(&raw[..]);
                Tx::parse(&mut cursor, testnet)?
            };

            let parsed_id = tx.id();
            if parsed_id != tx_id {
                return Err(TransactionError::IdMismatch {
                    expected: tx_id,
                    got: parsed_id,
                });
            }

            cache()
                .lock()
                .map_err(|_| TransactionError::CachePoisoned)?
                .insert(tx_id, tx.clone());

            Ok(tx)
        }
    }
}
