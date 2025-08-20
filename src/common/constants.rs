pub static PROJECT_NAME: &str = "sandooo";

pub fn get_env(key: &str) -> String {
    std::env::var(key).unwrap_or(String::from(""))
}

#[derive(Debug, Clone)]
pub struct Env {
    pub https_url: String,
    pub wss_url: String,
    pub bot_address: String,
    pub private_key: String,
    pub identity_key: String,
    pub telegram_token: String,
    pub telegram_chat_id: String,
    pub use_alert: bool,
    pub debug: bool,
}

impl Env {
    pub fn new() -> Self {
        Env {
            https_url: get_env("HTTPS_URL"),
            wss_url: get_env("WSS_URL"),
            bot_address: get_env("BOT_ADDRESS"),
            private_key: get_env("PRIVATE_KEY"),
            identity_key: get_env("IDENTITY_KEY"),
            telegram_token: get_env("TELEGRAM_TOKEN"),
            telegram_chat_id: get_env("TELEGRAM_CHAT_ID"),
            use_alert: get_env("USE_ALERT").parse::<bool>().unwrap(),
            debug: get_env("DEBUG").parse::<bool>().unwrap(),
        }
    }
}

/// Research-only environment configuration (no execution, no notifications)
#[derive(Debug, Clone)]
pub struct ResearchEnv {
    pub https_url: String,
    pub wss_url: String,
    pub debug: bool,
}

impl ResearchEnv {
    pub fn new() -> Self {
        ResearchEnv {
            https_url: get_env("HTTPS_URL"),
            wss_url: get_env("WSS_URL"),
            debug: get_env("DEBUG").parse::<bool>().unwrap_or(false),
        }
    }
}

pub static COINBASE: &str = "0xDAFEA492D9c6733ae3d56b7Ed1ADB60692c98Bc5"; // Flashbots Builder

pub static WETH: &str = "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2";
pub static USDT: &str = "0xdAC17F958D2ee523a2206206994597C13D831ec7";
pub static USDC: &str = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48";

/*
Can figure out the balance slot of ERC-20 tokens using the:
EvmSimulator::get_balance_slot method

However, note that this does not work for all tokens.
Especially tokens that are using proxy patterns.
*/
pub static WETH_BALANCE_SLOT: i32 = 3;
pub static USDT_BALANCE_SLOT: i32 = 2;
pub static USDC_BALANCE_SLOT: i32 = 9;

pub static WETH_DECIMALS: u8 = 18;
pub static USDT_DECIMALS: u8 = 6;
pub static USDC_DECIMALS: u8 = 6;


// Polygon (PoS) mainnet

pub const WETH_POLYGON: &str          = "0x7ceB23fD6bC0adD59E62ac25578270cFf1b9f619"; // WETH
pub const USDT_POLYGON: &str          = "0xC2132D05D31c914a87C6611C10748AEb04B58e8F"; // USDT
pub const USDC_POLYGON_BRIDGED: &str  = "0x2791Bca1f2de4661ED88A30C99A7a9449Aa84174"; // USDC.e (bridged)
pub const USDC_POLYGON_NATIVE: &str   = "0x3c499c542cEF5E3811e1192ce70d8cC03d5c3359"; // USDC (native by Circle)
pub const WMATIC: &str                = "0x0d500B1d8E8eF31E21C99d1Db9A6444d3ADf1270"; // Wrapped MATIC
pub const MATIC_NATIVE: &str          = "0x0000000000000000000000000000000000001010"; // native MATIC pseudo-address (not ERC-20)