use crate::keycodes::KC;
use embassy_time::Duration;

/// Name your keyboard
pub const BLE_NAME: &str = "Rustboard_RW";

/// Rows per half
pub const ROW_CNT: usize = 4;

/// Cols per half
pub const COL_CNT: usize = 6;

/// KeyMap total Layers
pub const LAYERS: usize = 2;

/// Specify if the keyboard is split
pub const SPLIT_PERIPHERAL: bool = true;

/// Peripheral address for connecting central to peripheral
pub const PERI_ADDRESS: [u8; 6] = [0xaf, 0xbf, 0x09, 0xda, 0x0f, 0xd4]; // ROSEWOOD

//*****************************************************************************************
// LAYER 0:
//
//X \ Y|  0  |  1  |  2  |  3  |  4  |  5  |           X \ Y|  6  |  7  |  8  |  9  |  10 |  11 |
//   0 |_____|__'__|__,__|__.__|__p__|__y__|              0 |__f__|__g__|__c__|__r__|__l__|_____|
//   1 |_____|__a__|__o__|__e__|__u__|__i__|              1 |__d__|__h__|__t__|__n__|__s__|_____|
//   2 |_____|_CTL_|__q__|__j__|__k__|__x__|              2 |__b__|__m__|__w__|__v__|__z__|_____|
//   3                   |SUPER|SPACE|SHIFT|              3 |_TAB_|ENTER|LYR_1|
//
//***********************************************************************************
// LAYER
//X \ Y|  0  |  1  |  2  |  3  |  4  |  5  |           X \ Y|  6  |  7  |  8  |  9  |  10 |  11 |
//   0 |_____|_ESC_|__7__|__8__|__9__|_PScr|              0 |_SLCK|__(__|__)__|__\__|__/__|_____|
//   1 |_____|_BSP_|__4__|__5__|__6__|_DEL_|              1 |__-__|_left|_down|__up_|right|_____|
//   2 |_____|__0__|__1__|__2__|__3__|_ALT_|              2 |__=__|__[__|__]__|__`__|__;__|_____|
//   3                   |SUPER|SPACE|SHIFT|              3 |_TAB_|ENTER|LYR_1|
//
//*****************************************************************************************
#[rustfmt::skip]
#[cfg(feature = "dvorak")]
pub fn provide_keymap() -> [[[KC; KEYMAP_COLS]; ROW_CNT]; LAYERS] {

[
    [
        /* LAYER 0 */  /*    COL 0         COL 1          COL 2          COL 3          COL 4           COL 5     |        |    COL 6         COL 7        COL 8       COL 9        COL 10      COL 11  */
        /*               +-----------+--------------+--------------+---------------+--------------+---------------+        +------------+--------------+-----------+-----------+------------+----------+*/
        /*  ROW 0  */ [/*|*/KC::BTL,/*|*/KC::Quote,/*|*/KC::Comma,/*|*/KC::Period,/*|*/KC::Pp,   /*|*/KC::Yy,    /*|        |*/KC::Ff, /*|*/KC::Gg,   /*|*/KC::Cc,/*|*/KC::Rr,/*|*/KC::Ll,/*|*/KC::EU,/*|*/],
        /*               +----------------+--------------+--------------+---------------+---------+---------------+        +------------+--------------+-----------+-----------+-----------+-----------+*/
        /*  ROW 1  */ [/*|*/KC::EU,/*|*/KC::Aa,   /*|*/ KC::Oo,  /*|*/KC::Ee,    /*|*/KC::Uu,   /*|*/KC::Ii,    /*|        |*/KC::Dd, /*|*/KC::Hh,   /*|*/KC::Tt,/*|*/KC::Nn,/*|*/KC::Ss,/*|*/KC::EU,/*|*/],
        /*               +----------------+--------------+--------------+---------------+---------+---------------+        +------------+--------------+-----------+-----------+-----------+-----------+*/
        /*  ROW 2  */ [/*|*/KC::EU,/*|*/KC::LCtrl,/*|*/ KC::Qq,  /*|*/KC::Jj,    /*|*/KC::Kk,   /*|*/KC::Xx,    /*|        |*/KC::Bb, /*|*/KC::Mm,   /*|*/KC::Ww,/*|*/KC::Vv,/*|*/KC::Zz,/*|*/KC::EU,/*|*/],
        /*               +----------------+--------------+--------------+---------------+---------+---------------+        +------------+--------------+-----------+-----------+-----------+-----------+*/
        /*  ROW 3  */ [/*|*/KC::EU,/*|*/KC::EU,   /*|*/ KC::EU,  /*|*/KC::LGUI,  /*|*/KC::Space,/*|*/KC::LShift,/*|        |*/KC::Tab,/*|*/KC::Enter,/*|*/KC::L1,/*|*/KC::EU,/*|*/KC::EU,/*|*/KC::EU,/*|*/ ],
        /*               +-----------+--------------+--------------+---------------+--------------+---------------+        +------------+--------------+-----------+-----------+-----------+-----------+*/
    ],
    [
        /* LAYER 1 */  /*    COL 0          COL 1           COL 2        COL 3         COL 4           COL 5     |          |     COL 6             COL 7                 COL 8                 COL 9                 COL 10           COL 11*/
        /*               +-----------+------------------+-----------+-------------+--------------+---------------+          +---------------+--------------------+---------------------+----------------------+------------------+-----------+*/
        /*  ROW 0  */ [/*|*/KC::EU,/*|*/KC::Escape,   /*|*/KC::K7,/*|*/KC::K8,  /*|*/KC::K9,   /*|*/KC::PrintS,/*|          |*/KC::EU,    /*|*/KC::OpenParens, /*|*/KC::CloseParens, /*|*/KC::Bslash,       /*|*/KC::Fslash,   /*|*/KC::EU,/*|*/],
        /*               +-----------+------------------+-----------+-------------+--------------+---------------+          +---------------+--------------------+---------------------+----------------------+------------------+-----------+*/
        /*  ROW 1  */ [/*|*/KC::EU,/*|*/KC::Backspace,/*|*/KC::K4,/*|*/KC::K5,  /*|*/KC::K6,   /*|*/KC::Delete,/*|          |*/KC::Dash,  /*|*/KC::LeftArr,    /*|*/KC::DownArr,     /*|*/KC::UpArr,        /*|*/KC::RightArr, /*|*/KC::EU,/*|*/],
        /*               +-----------+------------------+-----------+-------------+--------------+---------------+          +---------------+--------------------+---------------------+----------------------+------------------+-----------+*/
        /*  ROW 2  */ [/*|*/KC::EU,/*|*/KC::K0,       /*|*/KC::K1,/*|*/KC::K2,  /*|*/KC::K3,   /*|*/KC::LAlt,  /*|          |*/KC::Equal, /*|*/KC::OpenBracket,/*|*/KC::CloseBracket,/*|*/KC::BacktickTilde,/*|*/KC::SemiColon,/*|*/KC::EU,/*|*/],
        /*               +-----------+------------------+-----------+-------------+--------------+---------------+          +---------------+--------------------+---------------------+----------------------+------------------+-----------+*/
        /*  ROW 3  */ [/*|*/KC::EU,/*|*/KC::EU,       /*|*/KC::EU,/*|*/KC::LGUI,/*|*/KC::Space,/*|*/KC::LShift,/*|          |*/KC::Tab,   /*|*/KC::Enter,      /*|*/KC::L1,          /*|*/KC::EU,           /*|*/KC::EU,       /*|*/KC::EU,/*|*/],
        /*               +-----------+------------------+-----------+-------------+--------------+---------------+          +---------------+--------------------+---------------------+----------------------+------------------+-----------+*/
    ],
]}

/// Keymap cols
pub const KEYMAP_COLS: usize = COL_CNT + (SPLIT_PERIPHERAL as usize * COL_CNT);

/// Size of the registered matrix keys array
pub const MATRIX_KEYS_BUFFER: usize = 6;

/// Size of the registered matrix keys array for both halfs
pub const MATRIX_KEYS_COMB_BUFFER: usize = MATRIX_KEYS_BUFFER * 2;

/// Wait for a given time before entering sleep in ms
pub const ENTER_SLEEP_DEBOUNCE: u64 = 600000;

/// Key debounce period
pub const KEY_DEBOUNCE: Duration = Duration::from_millis(10);

#[cfg(not(feature = "col2row"))]
pub const P_OUT_CNT: usize = ROW_CNT;
#[cfg(not(feature = "col2row"))]
pub const P_IN_CNT: usize = COL_CNT;
#[cfg(feature = "col2row")]
pub const P_OUT_CNT: usize = COL_CNT;
#[cfg(feature = "col2row")]
pub const P_IN_CNT: usize = ROW_CNT;
