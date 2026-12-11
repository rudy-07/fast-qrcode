//! ISO/IEC 18004 RS block tables for versions 1..=40 and EC levels L/M/Q/H.

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ErrorCorrection {
    L = 1,
    M = 0,
    Q = 3,
    H = 2,
}

impl ErrorCorrection {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            1 => Some(Self::L),
            0 => Some(Self::M),
            3 => Some(Self::Q),
            2 => Some(Self::H),
            _ => None,
        }
    }
    #[inline(always)]
    pub const fn table_offset(self) -> usize {
        match self {
            Self::L => 0,
            Self::M => 1,
            Self::Q => 2,
            Self::H => 3,
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct RsBlockSpec {
    pub count: u8,
    pub total_count: u8,
    pub data_count: u8,
}

pub static RS_BLOCK_TABLE: [&[RsBlockSpec]; 160] = [
    &[RsBlockSpec {
        count: 1,
        total_count: 26,
        data_count: 19,
    }],
    &[RsBlockSpec {
        count: 1,
        total_count: 26,
        data_count: 16,
    }],
    &[RsBlockSpec {
        count: 1,
        total_count: 26,
        data_count: 13,
    }],
    &[RsBlockSpec {
        count: 1,
        total_count: 26,
        data_count: 9,
    }],
    &[RsBlockSpec {
        count: 1,
        total_count: 44,
        data_count: 34,
    }],
    &[RsBlockSpec {
        count: 1,
        total_count: 44,
        data_count: 28,
    }],
    &[RsBlockSpec {
        count: 1,
        total_count: 44,
        data_count: 22,
    }],
    &[RsBlockSpec {
        count: 1,
        total_count: 44,
        data_count: 16,
    }],
    &[RsBlockSpec {
        count: 1,
        total_count: 70,
        data_count: 55,
    }],
    &[RsBlockSpec {
        count: 1,
        total_count: 70,
        data_count: 44,
    }],
    &[RsBlockSpec {
        count: 2,
        total_count: 35,
        data_count: 17,
    }],
    &[RsBlockSpec {
        count: 2,
        total_count: 35,
        data_count: 13,
    }],
    &[RsBlockSpec {
        count: 1,
        total_count: 100,
        data_count: 80,
    }],
    &[RsBlockSpec {
        count: 2,
        total_count: 50,
        data_count: 32,
    }],
    &[RsBlockSpec {
        count: 2,
        total_count: 50,
        data_count: 24,
    }],
    &[RsBlockSpec {
        count: 4,
        total_count: 25,
        data_count: 9,
    }],
    &[RsBlockSpec {
        count: 1,
        total_count: 134,
        data_count: 108,
    }],
    &[RsBlockSpec {
        count: 2,
        total_count: 67,
        data_count: 43,
    }],
    &[
        RsBlockSpec {
            count: 2,
            total_count: 33,
            data_count: 15,
        },
        RsBlockSpec {
            count: 2,
            total_count: 34,
            data_count: 16,
        },
    ],
    &[
        RsBlockSpec {
            count: 2,
            total_count: 33,
            data_count: 11,
        },
        RsBlockSpec {
            count: 2,
            total_count: 34,
            data_count: 12,
        },
    ],
    &[RsBlockSpec {
        count: 2,
        total_count: 86,
        data_count: 68,
    }],
    &[RsBlockSpec {
        count: 4,
        total_count: 43,
        data_count: 27,
    }],
    &[RsBlockSpec {
        count: 4,
        total_count: 43,
        data_count: 19,
    }],
    &[RsBlockSpec {
        count: 4,
        total_count: 43,
        data_count: 15,
    }],
    &[RsBlockSpec {
        count: 2,
        total_count: 98,
        data_count: 78,
    }],
    &[RsBlockSpec {
        count: 4,
        total_count: 49,
        data_count: 31,
    }],
    &[
        RsBlockSpec {
            count: 2,
            total_count: 32,
            data_count: 14,
        },
        RsBlockSpec {
            count: 4,
            total_count: 33,
            data_count: 15,
        },
    ],
    &[
        RsBlockSpec {
            count: 4,
            total_count: 39,
            data_count: 13,
        },
        RsBlockSpec {
            count: 1,
            total_count: 40,
            data_count: 14,
        },
    ],
    &[RsBlockSpec {
        count: 2,
        total_count: 121,
        data_count: 97,
    }],
    &[
        RsBlockSpec {
            count: 2,
            total_count: 60,
            data_count: 38,
        },
        RsBlockSpec {
            count: 2,
            total_count: 61,
            data_count: 39,
        },
    ],
    &[
        RsBlockSpec {
            count: 4,
            total_count: 40,
            data_count: 18,
        },
        RsBlockSpec {
            count: 2,
            total_count: 41,
            data_count: 19,
        },
    ],
    &[
        RsBlockSpec {
            count: 4,
            total_count: 40,
            data_count: 14,
        },
        RsBlockSpec {
            count: 2,
            total_count: 41,
            data_count: 15,
        },
    ],
    &[RsBlockSpec {
        count: 2,
        total_count: 146,
        data_count: 116,
    }],
    &[
        RsBlockSpec {
            count: 3,
            total_count: 58,
            data_count: 36,
        },
        RsBlockSpec {
            count: 2,
            total_count: 59,
            data_count: 37,
        },
    ],
    &[
        RsBlockSpec {
            count: 4,
            total_count: 36,
            data_count: 16,
        },
        RsBlockSpec {
            count: 4,
            total_count: 37,
            data_count: 17,
        },
    ],
    &[
        RsBlockSpec {
            count: 4,
            total_count: 36,
            data_count: 12,
        },
        RsBlockSpec {
            count: 4,
            total_count: 37,
            data_count: 13,
        },
    ],
    &[
        RsBlockSpec {
            count: 2,
            total_count: 86,
            data_count: 68,
        },
        RsBlockSpec {
            count: 2,
            total_count: 87,
            data_count: 69,
        },
    ],
    &[
        RsBlockSpec {
            count: 4,
            total_count: 69,
            data_count: 43,
        },
        RsBlockSpec {
            count: 1,
            total_count: 70,
            data_count: 44,
        },
    ],
    &[
        RsBlockSpec {
            count: 6,
            total_count: 43,
            data_count: 19,
        },
        RsBlockSpec {
            count: 2,
            total_count: 44,
            data_count: 20,
        },
    ],
    &[
        RsBlockSpec {
            count: 6,
            total_count: 43,
            data_count: 15,
        },
        RsBlockSpec {
            count: 2,
            total_count: 44,
            data_count: 16,
        },
    ],
    &[RsBlockSpec {
        count: 4,
        total_count: 101,
        data_count: 81,
    }],
    &[
        RsBlockSpec {
            count: 1,
            total_count: 80,
            data_count: 50,
        },
        RsBlockSpec {
            count: 4,
            total_count: 81,
            data_count: 51,
        },
    ],
    &[
        RsBlockSpec {
            count: 4,
            total_count: 50,
            data_count: 22,
        },
        RsBlockSpec {
            count: 4,
            total_count: 51,
            data_count: 23,
        },
    ],
    &[
        RsBlockSpec {
            count: 3,
            total_count: 36,
            data_count: 12,
        },
        RsBlockSpec {
            count: 8,
            total_count: 37,
            data_count: 13,
        },
    ],
    &[
        RsBlockSpec {
            count: 2,
            total_count: 116,
            data_count: 92,
        },
        RsBlockSpec {
            count: 2,
            total_count: 117,
            data_count: 93,
        },
    ],
    &[
        RsBlockSpec {
            count: 6,
            total_count: 58,
            data_count: 36,
        },
        RsBlockSpec {
            count: 2,
            total_count: 59,
            data_count: 37,
        },
    ],
    &[
        RsBlockSpec {
            count: 4,
            total_count: 46,
            data_count: 20,
        },
        RsBlockSpec {
            count: 6,
            total_count: 47,
            data_count: 21,
        },
    ],
    &[
        RsBlockSpec {
            count: 7,
            total_count: 42,
            data_count: 14,
        },
        RsBlockSpec {
            count: 4,
            total_count: 43,
            data_count: 15,
        },
    ],
    &[RsBlockSpec {
        count: 4,
        total_count: 133,
        data_count: 107,
    }],
    &[
        RsBlockSpec {
            count: 8,
            total_count: 59,
            data_count: 37,
        },
        RsBlockSpec {
            count: 1,
            total_count: 60,
            data_count: 38,
        },
    ],
    &[
        RsBlockSpec {
            count: 8,
            total_count: 44,
            data_count: 20,
        },
        RsBlockSpec {
            count: 4,
            total_count: 45,
            data_count: 21,
        },
    ],
    &[
        RsBlockSpec {
            count: 12,
            total_count: 33,
            data_count: 11,
        },
        RsBlockSpec {
            count: 4,
            total_count: 34,
            data_count: 12,
        },
    ],
    &[
        RsBlockSpec {
            count: 3,
            total_count: 145,
            data_count: 115,
        },
        RsBlockSpec {
            count: 1,
            total_count: 146,
            data_count: 116,
        },
    ],
    &[
        RsBlockSpec {
            count: 4,
            total_count: 64,
            data_count: 40,
        },
        RsBlockSpec {
            count: 5,
            total_count: 65,
            data_count: 41,
        },
    ],
    &[
        RsBlockSpec {
            count: 11,
            total_count: 36,
            data_count: 16,
        },
        RsBlockSpec {
            count: 5,
            total_count: 37,
            data_count: 17,
        },
    ],
    &[
        RsBlockSpec {
            count: 11,
            total_count: 36,
            data_count: 12,
        },
        RsBlockSpec {
            count: 5,
            total_count: 37,
            data_count: 13,
        },
    ],
    &[
        RsBlockSpec {
            count: 5,
            total_count: 109,
            data_count: 87,
        },
        RsBlockSpec {
            count: 1,
            total_count: 110,
            data_count: 88,
        },
    ],
    &[
        RsBlockSpec {
            count: 5,
            total_count: 65,
            data_count: 41,
        },
        RsBlockSpec {
            count: 5,
            total_count: 66,
            data_count: 42,
        },
    ],
    &[
        RsBlockSpec {
            count: 5,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 7,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 11,
            total_count: 36,
            data_count: 12,
        },
        RsBlockSpec {
            count: 7,
            total_count: 37,
            data_count: 13,
        },
    ],
    &[
        RsBlockSpec {
            count: 5,
            total_count: 122,
            data_count: 98,
        },
        RsBlockSpec {
            count: 1,
            total_count: 123,
            data_count: 99,
        },
    ],
    &[
        RsBlockSpec {
            count: 7,
            total_count: 73,
            data_count: 45,
        },
        RsBlockSpec {
            count: 3,
            total_count: 74,
            data_count: 46,
        },
    ],
    &[
        RsBlockSpec {
            count: 15,
            total_count: 43,
            data_count: 19,
        },
        RsBlockSpec {
            count: 2,
            total_count: 44,
            data_count: 20,
        },
    ],
    &[
        RsBlockSpec {
            count: 3,
            total_count: 45,
            data_count: 15,
        },
        RsBlockSpec {
            count: 13,
            total_count: 46,
            data_count: 16,
        },
    ],
    &[
        RsBlockSpec {
            count: 1,
            total_count: 135,
            data_count: 107,
        },
        RsBlockSpec {
            count: 5,
            total_count: 136,
            data_count: 108,
        },
    ],
    &[
        RsBlockSpec {
            count: 10,
            total_count: 74,
            data_count: 46,
        },
        RsBlockSpec {
            count: 1,
            total_count: 75,
            data_count: 47,
        },
    ],
    &[
        RsBlockSpec {
            count: 1,
            total_count: 50,
            data_count: 22,
        },
        RsBlockSpec {
            count: 15,
            total_count: 51,
            data_count: 23,
        },
    ],
    &[
        RsBlockSpec {
            count: 2,
            total_count: 42,
            data_count: 14,
        },
        RsBlockSpec {
            count: 17,
            total_count: 43,
            data_count: 15,
        },
    ],
    &[
        RsBlockSpec {
            count: 5,
            total_count: 150,
            data_count: 120,
        },
        RsBlockSpec {
            count: 1,
            total_count: 151,
            data_count: 121,
        },
    ],
    &[
        RsBlockSpec {
            count: 9,
            total_count: 69,
            data_count: 43,
        },
        RsBlockSpec {
            count: 4,
            total_count: 70,
            data_count: 44,
        },
    ],
    &[
        RsBlockSpec {
            count: 17,
            total_count: 50,
            data_count: 22,
        },
        RsBlockSpec {
            count: 1,
            total_count: 51,
            data_count: 23,
        },
    ],
    &[
        RsBlockSpec {
            count: 2,
            total_count: 42,
            data_count: 14,
        },
        RsBlockSpec {
            count: 19,
            total_count: 43,
            data_count: 15,
        },
    ],
    &[
        RsBlockSpec {
            count: 3,
            total_count: 141,
            data_count: 113,
        },
        RsBlockSpec {
            count: 4,
            total_count: 142,
            data_count: 114,
        },
    ],
    &[
        RsBlockSpec {
            count: 3,
            total_count: 70,
            data_count: 44,
        },
        RsBlockSpec {
            count: 11,
            total_count: 71,
            data_count: 45,
        },
    ],
    &[
        RsBlockSpec {
            count: 17,
            total_count: 47,
            data_count: 21,
        },
        RsBlockSpec {
            count: 4,
            total_count: 48,
            data_count: 22,
        },
    ],
    &[
        RsBlockSpec {
            count: 9,
            total_count: 39,
            data_count: 13,
        },
        RsBlockSpec {
            count: 16,
            total_count: 40,
            data_count: 14,
        },
    ],
    &[
        RsBlockSpec {
            count: 3,
            total_count: 135,
            data_count: 107,
        },
        RsBlockSpec {
            count: 5,
            total_count: 136,
            data_count: 108,
        },
    ],
    &[
        RsBlockSpec {
            count: 3,
            total_count: 67,
            data_count: 41,
        },
        RsBlockSpec {
            count: 13,
            total_count: 68,
            data_count: 42,
        },
    ],
    &[
        RsBlockSpec {
            count: 15,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 5,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 15,
            total_count: 43,
            data_count: 15,
        },
        RsBlockSpec {
            count: 10,
            total_count: 44,
            data_count: 16,
        },
    ],
    &[
        RsBlockSpec {
            count: 4,
            total_count: 144,
            data_count: 116,
        },
        RsBlockSpec {
            count: 4,
            total_count: 145,
            data_count: 117,
        },
    ],
    &[RsBlockSpec {
        count: 17,
        total_count: 68,
        data_count: 42,
    }],
    &[
        RsBlockSpec {
            count: 17,
            total_count: 50,
            data_count: 22,
        },
        RsBlockSpec {
            count: 6,
            total_count: 51,
            data_count: 23,
        },
    ],
    &[
        RsBlockSpec {
            count: 19,
            total_count: 46,
            data_count: 16,
        },
        RsBlockSpec {
            count: 6,
            total_count: 47,
            data_count: 17,
        },
    ],
    &[
        RsBlockSpec {
            count: 2,
            total_count: 139,
            data_count: 111,
        },
        RsBlockSpec {
            count: 7,
            total_count: 140,
            data_count: 112,
        },
    ],
    &[RsBlockSpec {
        count: 17,
        total_count: 74,
        data_count: 46,
    }],
    &[
        RsBlockSpec {
            count: 7,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 16,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[RsBlockSpec {
        count: 34,
        total_count: 37,
        data_count: 13,
    }],
    &[
        RsBlockSpec {
            count: 4,
            total_count: 151,
            data_count: 121,
        },
        RsBlockSpec {
            count: 5,
            total_count: 152,
            data_count: 122,
        },
    ],
    &[
        RsBlockSpec {
            count: 4,
            total_count: 75,
            data_count: 47,
        },
        RsBlockSpec {
            count: 14,
            total_count: 76,
            data_count: 48,
        },
    ],
    &[
        RsBlockSpec {
            count: 11,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 14,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 16,
            total_count: 45,
            data_count: 15,
        },
        RsBlockSpec {
            count: 14,
            total_count: 46,
            data_count: 16,
        },
    ],
    &[
        RsBlockSpec {
            count: 6,
            total_count: 147,
            data_count: 117,
        },
        RsBlockSpec {
            count: 4,
            total_count: 148,
            data_count: 118,
        },
    ],
    &[
        RsBlockSpec {
            count: 6,
            total_count: 73,
            data_count: 45,
        },
        RsBlockSpec {
            count: 14,
            total_count: 74,
            data_count: 46,
        },
    ],
    &[
        RsBlockSpec {
            count: 11,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 16,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 30,
            total_count: 46,
            data_count: 16,
        },
        RsBlockSpec {
            count: 2,
            total_count: 47,
            data_count: 17,
        },
    ],
    &[
        RsBlockSpec {
            count: 8,
            total_count: 132,
            data_count: 106,
        },
        RsBlockSpec {
            count: 4,
            total_count: 133,
            data_count: 107,
        },
    ],
    &[
        RsBlockSpec {
            count: 8,
            total_count: 75,
            data_count: 47,
        },
        RsBlockSpec {
            count: 13,
            total_count: 76,
            data_count: 48,
        },
    ],
    &[
        RsBlockSpec {
            count: 7,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 22,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 22,
            total_count: 45,
            data_count: 15,
        },
        RsBlockSpec {
            count: 13,
            total_count: 46,
            data_count: 16,
        },
    ],
    &[
        RsBlockSpec {
            count: 10,
            total_count: 142,
            data_count: 114,
        },
        RsBlockSpec {
            count: 2,
            total_count: 143,
            data_count: 115,
        },
    ],
    &[
        RsBlockSpec {
            count: 19,
            total_count: 74,
            data_count: 46,
        },
        RsBlockSpec {
            count: 4,
            total_count: 75,
            data_count: 47,
        },
    ],
    &[
        RsBlockSpec {
            count: 28,
            total_count: 50,
            data_count: 22,
        },
        RsBlockSpec {
            count: 6,
            total_count: 51,
            data_count: 23,
        },
    ],
    &[
        RsBlockSpec {
            count: 33,
            total_count: 46,
            data_count: 16,
        },
        RsBlockSpec {
            count: 4,
            total_count: 47,
            data_count: 17,
        },
    ],
    &[
        RsBlockSpec {
            count: 8,
            total_count: 152,
            data_count: 122,
        },
        RsBlockSpec {
            count: 4,
            total_count: 153,
            data_count: 123,
        },
    ],
    &[
        RsBlockSpec {
            count: 22,
            total_count: 73,
            data_count: 45,
        },
        RsBlockSpec {
            count: 3,
            total_count: 74,
            data_count: 46,
        },
    ],
    &[
        RsBlockSpec {
            count: 8,
            total_count: 53,
            data_count: 23,
        },
        RsBlockSpec {
            count: 26,
            total_count: 54,
            data_count: 24,
        },
    ],
    &[
        RsBlockSpec {
            count: 12,
            total_count: 45,
            data_count: 15,
        },
        RsBlockSpec {
            count: 28,
            total_count: 46,
            data_count: 16,
        },
    ],
    &[
        RsBlockSpec {
            count: 3,
            total_count: 147,
            data_count: 117,
        },
        RsBlockSpec {
            count: 10,
            total_count: 148,
            data_count: 118,
        },
    ],
    &[
        RsBlockSpec {
            count: 3,
            total_count: 73,
            data_count: 45,
        },
        RsBlockSpec {
            count: 23,
            total_count: 74,
            data_count: 46,
        },
    ],
    &[
        RsBlockSpec {
            count: 4,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 31,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 11,
            total_count: 45,
            data_count: 15,
        },
        RsBlockSpec {
            count: 31,
            total_count: 46,
            data_count: 16,
        },
    ],
    &[
        RsBlockSpec {
            count: 7,
            total_count: 146,
            data_count: 116,
        },
        RsBlockSpec {
            count: 7,
            total_count: 147,
            data_count: 117,
        },
    ],
    &[
        RsBlockSpec {
            count: 21,
            total_count: 73,
            data_count: 45,
        },
        RsBlockSpec {
            count: 7,
            total_count: 74,
            data_count: 46,
        },
    ],
    &[
        RsBlockSpec {
            count: 1,
            total_count: 53,
            data_count: 23,
        },
        RsBlockSpec {
            count: 37,
            total_count: 54,
            data_count: 24,
        },
    ],
    &[
        RsBlockSpec {
            count: 19,
            total_count: 45,
            data_count: 15,
        },
        RsBlockSpec {
            count: 26,
            total_count: 46,
            data_count: 16,
        },
    ],
    &[
        RsBlockSpec {
            count: 5,
            total_count: 145,
            data_count: 115,
        },
        RsBlockSpec {
            count: 10,
            total_count: 146,
            data_count: 116,
        },
    ],
    &[
        RsBlockSpec {
            count: 19,
            total_count: 75,
            data_count: 47,
        },
        RsBlockSpec {
            count: 10,
            total_count: 76,
            data_count: 48,
        },
    ],
    &[
        RsBlockSpec {
            count: 15,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 25,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 23,
            total_count: 45,
            data_count: 15,
        },
        RsBlockSpec {
            count: 25,
            total_count: 46,
            data_count: 16,
        },
    ],
    &[
        RsBlockSpec {
            count: 13,
            total_count: 145,
            data_count: 115,
        },
        RsBlockSpec {
            count: 3,
            total_count: 146,
            data_count: 116,
        },
    ],
    &[
        RsBlockSpec {
            count: 2,
            total_count: 74,
            data_count: 46,
        },
        RsBlockSpec {
            count: 29,
            total_count: 75,
            data_count: 47,
        },
    ],
    &[
        RsBlockSpec {
            count: 42,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 1,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 23,
            total_count: 45,
            data_count: 15,
        },
        RsBlockSpec {
            count: 28,
            total_count: 46,
            data_count: 16,
        },
    ],
    &[RsBlockSpec {
        count: 17,
        total_count: 145,
        data_count: 115,
    }],
    &[
        RsBlockSpec {
            count: 10,
            total_count: 74,
            data_count: 46,
        },
        RsBlockSpec {
            count: 23,
            total_count: 75,
            data_count: 47,
        },
    ],
    &[
        RsBlockSpec {
            count: 10,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 35,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 19,
            total_count: 45,
            data_count: 15,
        },
        RsBlockSpec {
            count: 35,
            total_count: 46,
            data_count: 16,
        },
    ],
    &[
        RsBlockSpec {
            count: 17,
            total_count: 145,
            data_count: 115,
        },
        RsBlockSpec {
            count: 1,
            total_count: 146,
            data_count: 116,
        },
    ],
    &[
        RsBlockSpec {
            count: 14,
            total_count: 74,
            data_count: 46,
        },
        RsBlockSpec {
            count: 21,
            total_count: 75,
            data_count: 47,
        },
    ],
    &[
        RsBlockSpec {
            count: 29,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 19,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 11,
            total_count: 45,
            data_count: 15,
        },
        RsBlockSpec {
            count: 46,
            total_count: 46,
            data_count: 16,
        },
    ],
    &[
        RsBlockSpec {
            count: 13,
            total_count: 145,
            data_count: 115,
        },
        RsBlockSpec {
            count: 6,
            total_count: 146,
            data_count: 116,
        },
    ],
    &[
        RsBlockSpec {
            count: 14,
            total_count: 74,
            data_count: 46,
        },
        RsBlockSpec {
            count: 23,
            total_count: 75,
            data_count: 47,
        },
    ],
    &[
        RsBlockSpec {
            count: 44,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 7,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 59,
            total_count: 46,
            data_count: 16,
        },
        RsBlockSpec {
            count: 1,
            total_count: 47,
            data_count: 17,
        },
    ],
    &[
        RsBlockSpec {
            count: 12,
            total_count: 151,
            data_count: 121,
        },
        RsBlockSpec {
            count: 7,
            total_count: 152,
            data_count: 122,
        },
    ],
    &[
        RsBlockSpec {
            count: 12,
            total_count: 75,
            data_count: 47,
        },
        RsBlockSpec {
            count: 26,
            total_count: 76,
            data_count: 48,
        },
    ],
    &[
        RsBlockSpec {
            count: 39,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 14,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 22,
            total_count: 45,
            data_count: 15,
        },
        RsBlockSpec {
            count: 41,
            total_count: 46,
            data_count: 16,
        },
    ],
    &[
        RsBlockSpec {
            count: 6,
            total_count: 151,
            data_count: 121,
        },
        RsBlockSpec {
            count: 14,
            total_count: 152,
            data_count: 122,
        },
    ],
    &[
        RsBlockSpec {
            count: 6,
            total_count: 75,
            data_count: 47,
        },
        RsBlockSpec {
            count: 34,
            total_count: 76,
            data_count: 48,
        },
    ],
    &[
        RsBlockSpec {
            count: 46,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 10,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 2,
            total_count: 45,
            data_count: 15,
        },
        RsBlockSpec {
            count: 64,
            total_count: 46,
            data_count: 16,
        },
    ],
    &[
        RsBlockSpec {
            count: 17,
            total_count: 152,
            data_count: 122,
        },
        RsBlockSpec {
            count: 4,
            total_count: 153,
            data_count: 123,
        },
    ],
    &[
        RsBlockSpec {
            count: 29,
            total_count: 74,
            data_count: 46,
        },
        RsBlockSpec {
            count: 14,
            total_count: 75,
            data_count: 47,
        },
    ],
    &[
        RsBlockSpec {
            count: 49,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 10,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 24,
            total_count: 45,
            data_count: 15,
        },
        RsBlockSpec {
            count: 46,
            total_count: 46,
            data_count: 16,
        },
    ],
    &[
        RsBlockSpec {
            count: 4,
            total_count: 152,
            data_count: 122,
        },
        RsBlockSpec {
            count: 18,
            total_count: 153,
            data_count: 123,
        },
    ],
    &[
        RsBlockSpec {
            count: 13,
            total_count: 74,
            data_count: 46,
        },
        RsBlockSpec {
            count: 32,
            total_count: 75,
            data_count: 47,
        },
    ],
    &[
        RsBlockSpec {
            count: 48,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 14,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 42,
            total_count: 45,
            data_count: 15,
        },
        RsBlockSpec {
            count: 32,
            total_count: 46,
            data_count: 16,
        },
    ],
    &[
        RsBlockSpec {
            count: 20,
            total_count: 147,
            data_count: 117,
        },
        RsBlockSpec {
            count: 4,
            total_count: 148,
            data_count: 118,
        },
    ],
    &[
        RsBlockSpec {
            count: 40,
            total_count: 75,
            data_count: 47,
        },
        RsBlockSpec {
            count: 7,
            total_count: 76,
            data_count: 48,
        },
    ],
    &[
        RsBlockSpec {
            count: 43,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 22,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 10,
            total_count: 45,
            data_count: 15,
        },
        RsBlockSpec {
            count: 67,
            total_count: 46,
            data_count: 16,
        },
    ],
    &[
        RsBlockSpec {
            count: 19,
            total_count: 148,
            data_count: 118,
        },
        RsBlockSpec {
            count: 6,
            total_count: 149,
            data_count: 119,
        },
    ],
    &[
        RsBlockSpec {
            count: 18,
            total_count: 75,
            data_count: 47,
        },
        RsBlockSpec {
            count: 31,
            total_count: 76,
            data_count: 48,
        },
    ],
    &[
        RsBlockSpec {
            count: 34,
            total_count: 54,
            data_count: 24,
        },
        RsBlockSpec {
            count: 34,
            total_count: 55,
            data_count: 25,
        },
    ],
    &[
        RsBlockSpec {
            count: 20,
            total_count: 45,
            data_count: 15,
        },
        RsBlockSpec {
            count: 61,
            total_count: 46,
            data_count: 16,
        },
    ],
];

pub fn rs_blocks(version: u8, ec: ErrorCorrection) -> &'static [RsBlockSpec] {
    RS_BLOCK_TABLE[(version as usize - 1) * 4 + ec.table_offset()]
}

pub static PATTERN_POSITION_TABLE: [&[u8]; 40] = [
    &[],
    &[6, 18],
    &[6, 22],
    &[6, 26],
    &[6, 30],
    &[6, 34],
    &[6, 22, 38],
    &[6, 24, 42],
    &[6, 26, 46],
    &[6, 28, 50],
    &[6, 30, 54],
    &[6, 32, 58],
    &[6, 34, 62],
    &[6, 26, 46, 66],
    &[6, 26, 48, 70],
    &[6, 26, 50, 74],
    &[6, 30, 54, 78],
    &[6, 30, 56, 82],
    &[6, 30, 58, 86],
    &[6, 34, 62, 90],
    &[6, 28, 50, 72, 94],
    &[6, 26, 50, 74, 98],
    &[6, 30, 54, 78, 102],
    &[6, 28, 54, 80, 106],
    &[6, 32, 58, 84, 110],
    &[6, 30, 58, 86, 114],
    &[6, 34, 62, 90, 118],
    &[6, 26, 50, 74, 98, 122],
    &[6, 30, 54, 78, 102, 126],
    &[6, 26, 52, 78, 104, 130],
    &[6, 30, 56, 82, 108, 134],
    &[6, 34, 60, 86, 112, 138],
    &[6, 30, 58, 86, 114, 142],
    &[6, 34, 62, 90, 118, 146],
    &[6, 30, 54, 78, 102, 126, 150],
    &[6, 24, 50, 76, 102, 128, 154],
    &[6, 28, 54, 80, 106, 132, 158],
    &[6, 32, 58, 84, 110, 136, 162],
    &[6, 26, 54, 82, 110, 138, 166],
    &[6, 30, 58, 86, 114, 142, 170],
];
