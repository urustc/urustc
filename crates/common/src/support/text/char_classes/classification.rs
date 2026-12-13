//! Translation of dev/src/preprocess/lexer/char_classes.cpp.

struct CodePointRange<T> {
    first: T,
    last: T,
}

type UnicodeRange = CodePointRange<i32>;
type BmpRange = CodePointRange<u16>;

static kAnnexE1AllowedRanges: [UnicodeRange; 45] = [
    CodePointRange {
        first: 0xA8,
        last: 0xA8,
    },
    CodePointRange {
        first: 0xAA,
        last: 0xAA,
    },
    CodePointRange {
        first: 0xAD,
        last: 0xAD,
    },
    CodePointRange {
        first: 0xAF,
        last: 0xAF,
    },
    CodePointRange {
        first: 0xB2,
        last: 0xB5,
    },
    CodePointRange {
        first: 0xB7,
        last: 0xBA,
    },
    CodePointRange {
        first: 0xBC,
        last: 0xBE,
    },
    CodePointRange {
        first: 0xC0,
        last: 0xD6,
    },
    CodePointRange {
        first: 0xD8,
        last: 0xF6,
    },
    CodePointRange {
        first: 0xF8,
        last: 0xFF,
    },
    CodePointRange {
        first: 0x100,
        last: 0x167F,
    },
    CodePointRange {
        first: 0x1681,
        last: 0x180D,
    },
    CodePointRange {
        first: 0x180F,
        last: 0x1FFF,
    },
    CodePointRange {
        first: 0x200B,
        last: 0x200D,
    },
    CodePointRange {
        first: 0x202A,
        last: 0x202E,
    },
    CodePointRange {
        first: 0x203F,
        last: 0x2040,
    },
    CodePointRange {
        first: 0x2054,
        last: 0x2054,
    },
    CodePointRange {
        first: 0x2060,
        last: 0x206F,
    },
    CodePointRange {
        first: 0x2070,
        last: 0x218F,
    },
    CodePointRange {
        first: 0x2460,
        last: 0x24FF,
    },
    CodePointRange {
        first: 0x2776,
        last: 0x2793,
    },
    CodePointRange {
        first: 0x2C00,
        last: 0x2DFF,
    },
    CodePointRange {
        first: 0x2E80,
        last: 0x2FFF,
    },
    CodePointRange {
        first: 0x3004,
        last: 0x3007,
    },
    CodePointRange {
        first: 0x3021,
        last: 0x302F,
    },
    CodePointRange {
        first: 0x3031,
        last: 0x303F,
    },
    CodePointRange {
        first: 0x3040,
        last: 0xD7FF,
    },
    CodePointRange {
        first: 0xF900,
        last: 0xFD3D,
    },
    CodePointRange {
        first: 0xFD40,
        last: 0xFDCF,
    },
    CodePointRange {
        first: 0xFDF0,
        last: 0xFE44,
    },
    CodePointRange {
        first: 0xFE47,
        last: 0xFFFD,
    },
    CodePointRange {
        first: 0x10000,
        last: 0x1FFFD,
    },
    CodePointRange {
        first: 0x20000,
        last: 0x2FFFD,
    },
    CodePointRange {
        first: 0x30000,
        last: 0x3FFFD,
    },
    CodePointRange {
        first: 0x40000,
        last: 0x4FFFD,
    },
    CodePointRange {
        first: 0x50000,
        last: 0x5FFFD,
    },
    CodePointRange {
        first: 0x60000,
        last: 0x6FFFD,
    },
    CodePointRange {
        first: 0x70000,
        last: 0x7FFFD,
    },
    CodePointRange {
        first: 0x80000,
        last: 0x8FFFD,
    },
    CodePointRange {
        first: 0x90000,
        last: 0x9FFFD,
    },
    CodePointRange {
        first: 0xA0000,
        last: 0xAFFFD,
    },
    CodePointRange {
        first: 0xB0000,
        last: 0xBFFFD,
    },
    CodePointRange {
        first: 0xC0000,
        last: 0xCFFFD,
    },
    CodePointRange {
        first: 0xD0000,
        last: 0xDFFFD,
    },
    CodePointRange {
        first: 0xE0000,
        last: 0xEFFFD,
    },
];

static kAnnexE2DisallowedInitiallyRanges: [UnicodeRange; 4] = [
    CodePointRange {
        first: 0x300,
        last: 0x36F,
    },
    CodePointRange {
        first: 0x1DC0,
        last: 0x1DFF,
    },
    CodePointRange {
        first: 0x20D0,
        last: 0x20FF,
    },
    CodePointRange {
        first: 0xFE20,
        last: 0xFE2F,
    },
];

static kC99AllowedRanges: [BmpRange; 245] = [
    BmpRange {
        first: 0x00AA,
        last: 0x00AA,
    },
    BmpRange {
        first: 0x00B5,
        last: 0x00B5,
    },
    BmpRange {
        first: 0x00B7,
        last: 0x00B7,
    },
    BmpRange {
        first: 0x00BA,
        last: 0x00BA,
    },
    BmpRange {
        first: 0x00C0,
        last: 0x00D6,
    },
    BmpRange {
        first: 0x00D8,
        last: 0x00F6,
    },
    BmpRange {
        first: 0x00F8,
        last: 0x01F5,
    },
    BmpRange {
        first: 0x01FA,
        last: 0x0217,
    },
    BmpRange {
        first: 0x0250,
        last: 0x02A8,
    },
    BmpRange {
        first: 0x02B0,
        last: 0x02B8,
    },
    BmpRange {
        first: 0x02BB,
        last: 0x02BB,
    },
    BmpRange {
        first: 0x02BD,
        last: 0x02C1,
    },
    BmpRange {
        first: 0x02D0,
        last: 0x02D1,
    },
    BmpRange {
        first: 0x02E0,
        last: 0x02E4,
    },
    BmpRange {
        first: 0x037A,
        last: 0x037A,
    },
    BmpRange {
        first: 0x0386,
        last: 0x0386,
    },
    BmpRange {
        first: 0x0388,
        last: 0x038A,
    },
    BmpRange {
        first: 0x038C,
        last: 0x038C,
    },
    BmpRange {
        first: 0x038E,
        last: 0x03A1,
    },
    BmpRange {
        first: 0x03A3,
        last: 0x03CE,
    },
    BmpRange {
        first: 0x03D0,
        last: 0x03D6,
    },
    BmpRange {
        first: 0x03DA,
        last: 0x03DA,
    },
    BmpRange {
        first: 0x03DC,
        last: 0x03DC,
    },
    BmpRange {
        first: 0x03DE,
        last: 0x03DE,
    },
    BmpRange {
        first: 0x03E0,
        last: 0x03E0,
    },
    BmpRange {
        first: 0x03E2,
        last: 0x03F3,
    },
    BmpRange {
        first: 0x0401,
        last: 0x040C,
    },
    BmpRange {
        first: 0x040E,
        last: 0x044F,
    },
    BmpRange {
        first: 0x0451,
        last: 0x045C,
    },
    BmpRange {
        first: 0x045E,
        last: 0x0481,
    },
    BmpRange {
        first: 0x0490,
        last: 0x04C4,
    },
    BmpRange {
        first: 0x04C7,
        last: 0x04C8,
    },
    BmpRange {
        first: 0x04CB,
        last: 0x04CC,
    },
    BmpRange {
        first: 0x04D0,
        last: 0x04EB,
    },
    BmpRange {
        first: 0x04EE,
        last: 0x04F5,
    },
    BmpRange {
        first: 0x04F8,
        last: 0x04F9,
    },
    BmpRange {
        first: 0x0531,
        last: 0x0556,
    },
    BmpRange {
        first: 0x0559,
        last: 0x0559,
    },
    BmpRange {
        first: 0x0561,
        last: 0x0587,
    },
    BmpRange {
        first: 0x05B0,
        last: 0x05B9,
    },
    BmpRange {
        first: 0x05BB,
        last: 0x05BD,
    },
    BmpRange {
        first: 0x05BF,
        last: 0x05BF,
    },
    BmpRange {
        first: 0x05C1,
        last: 0x05C2,
    },
    BmpRange {
        first: 0x05D0,
        last: 0x05EA,
    },
    BmpRange {
        first: 0x05F0,
        last: 0x05F2,
    },
    BmpRange {
        first: 0x0621,
        last: 0x063A,
    },
    BmpRange {
        first: 0x0640,
        last: 0x0652,
    },
    BmpRange {
        first: 0x0660,
        last: 0x0669,
    },
    BmpRange {
        first: 0x0670,
        last: 0x06B7,
    },
    BmpRange {
        first: 0x06BA,
        last: 0x06BE,
    },
    BmpRange {
        first: 0x06C0,
        last: 0x06CE,
    },
    BmpRange {
        first: 0x06D0,
        last: 0x06DC,
    },
    BmpRange {
        first: 0x06E5,
        last: 0x06E8,
    },
    BmpRange {
        first: 0x06EA,
        last: 0x06ED,
    },
    BmpRange {
        first: 0x06F0,
        last: 0x06F9,
    },
    BmpRange {
        first: 0x0901,
        last: 0x0903,
    },
    BmpRange {
        first: 0x0905,
        last: 0x0939,
    },
    BmpRange {
        first: 0x093D,
        last: 0x094D,
    },
    BmpRange {
        first: 0x0950,
        last: 0x0952,
    },
    BmpRange {
        first: 0x0958,
        last: 0x0963,
    },
    BmpRange {
        first: 0x0966,
        last: 0x096F,
    },
    BmpRange {
        first: 0x0981,
        last: 0x0983,
    },
    BmpRange {
        first: 0x0985,
        last: 0x098C,
    },
    BmpRange {
        first: 0x098F,
        last: 0x0990,
    },
    BmpRange {
        first: 0x0993,
        last: 0x09A8,
    },
    BmpRange {
        first: 0x09AA,
        last: 0x09B0,
    },
    BmpRange {
        first: 0x09B2,
        last: 0x09B2,
    },
    BmpRange {
        first: 0x09B6,
        last: 0x09B9,
    },
    BmpRange {
        first: 0x09BE,
        last: 0x09C4,
    },
    BmpRange {
        first: 0x09C7,
        last: 0x09C8,
    },
    BmpRange {
        first: 0x09CB,
        last: 0x09CD,
    },
    BmpRange {
        first: 0x09DC,
        last: 0x09DD,
    },
    BmpRange {
        first: 0x09DF,
        last: 0x09E3,
    },
    BmpRange {
        first: 0x09E6,
        last: 0x09F1,
    },
    BmpRange {
        first: 0x0A02,
        last: 0x0A02,
    },
    BmpRange {
        first: 0x0A05,
        last: 0x0A0A,
    },
    BmpRange {
        first: 0x0A0F,
        last: 0x0A10,
    },
    BmpRange {
        first: 0x0A13,
        last: 0x0A28,
    },
    BmpRange {
        first: 0x0A2A,
        last: 0x0A30,
    },
    BmpRange {
        first: 0x0A32,
        last: 0x0A33,
    },
    BmpRange {
        first: 0x0A35,
        last: 0x0A36,
    },
    BmpRange {
        first: 0x0A38,
        last: 0x0A39,
    },
    BmpRange {
        first: 0x0A3E,
        last: 0x0A42,
    },
    BmpRange {
        first: 0x0A47,
        last: 0x0A48,
    },
    BmpRange {
        first: 0x0A4B,
        last: 0x0A4D,
    },
    BmpRange {
        first: 0x0A59,
        last: 0x0A5C,
    },
    BmpRange {
        first: 0x0A5E,
        last: 0x0A5E,
    },
    BmpRange {
        first: 0x0A66,
        last: 0x0A6F,
    },
    BmpRange {
        first: 0x0A74,
        last: 0x0A74,
    },
    BmpRange {
        first: 0x0A81,
        last: 0x0A83,
    },
    BmpRange {
        first: 0x0A85,
        last: 0x0A8B,
    },
    BmpRange {
        first: 0x0A8D,
        last: 0x0A8D,
    },
    BmpRange {
        first: 0x0A8F,
        last: 0x0A91,
    },
    BmpRange {
        first: 0x0A93,
        last: 0x0AA8,
    },
    BmpRange {
        first: 0x0AAA,
        last: 0x0AB0,
    },
    BmpRange {
        first: 0x0AB2,
        last: 0x0AB3,
    },
    BmpRange {
        first: 0x0AB5,
        last: 0x0AB9,
    },
    BmpRange {
        first: 0x0ABD,
        last: 0x0AC5,
    },
    BmpRange {
        first: 0x0AC7,
        last: 0x0AC9,
    },
    BmpRange {
        first: 0x0ACB,
        last: 0x0ACD,
    },
    BmpRange {
        first: 0x0AD0,
        last: 0x0AD0,
    },
    BmpRange {
        first: 0x0AE0,
        last: 0x0AE0,
    },
    BmpRange {
        first: 0x0AE6,
        last: 0x0AEF,
    },
    BmpRange {
        first: 0x0B01,
        last: 0x0B03,
    },
    BmpRange {
        first: 0x0B05,
        last: 0x0B0C,
    },
    BmpRange {
        first: 0x0B0F,
        last: 0x0B10,
    },
    BmpRange {
        first: 0x0B13,
        last: 0x0B28,
    },
    BmpRange {
        first: 0x0B2A,
        last: 0x0B30,
    },
    BmpRange {
        first: 0x0B32,
        last: 0x0B33,
    },
    BmpRange {
        first: 0x0B36,
        last: 0x0B39,
    },
    BmpRange {
        first: 0x0B3D,
        last: 0x0B43,
    },
    BmpRange {
        first: 0x0B47,
        last: 0x0B48,
    },
    BmpRange {
        first: 0x0B4B,
        last: 0x0B4D,
    },
    BmpRange {
        first: 0x0B5C,
        last: 0x0B5D,
    },
    BmpRange {
        first: 0x0B5F,
        last: 0x0B61,
    },
    BmpRange {
        first: 0x0B66,
        last: 0x0B6F,
    },
    BmpRange {
        first: 0x0B82,
        last: 0x0B83,
    },
    BmpRange {
        first: 0x0B85,
        last: 0x0B8A,
    },
    BmpRange {
        first: 0x0B8E,
        last: 0x0B90,
    },
    BmpRange {
        first: 0x0B92,
        last: 0x0B95,
    },
    BmpRange {
        first: 0x0B99,
        last: 0x0B9A,
    },
    BmpRange {
        first: 0x0B9C,
        last: 0x0B9C,
    },
    BmpRange {
        first: 0x0B9E,
        last: 0x0B9F,
    },
    BmpRange {
        first: 0x0BA3,
        last: 0x0BA4,
    },
    BmpRange {
        first: 0x0BA8,
        last: 0x0BAA,
    },
    BmpRange {
        first: 0x0BAE,
        last: 0x0BB5,
    },
    BmpRange {
        first: 0x0BB7,
        last: 0x0BB9,
    },
    BmpRange {
        first: 0x0BBE,
        last: 0x0BC2,
    },
    BmpRange {
        first: 0x0BC6,
        last: 0x0BC8,
    },
    BmpRange {
        first: 0x0BCA,
        last: 0x0BCD,
    },
    BmpRange {
        first: 0x0BE7,
        last: 0x0BEF,
    },
    BmpRange {
        first: 0x0C01,
        last: 0x0C03,
    },
    BmpRange {
        first: 0x0C05,
        last: 0x0C0C,
    },
    BmpRange {
        first: 0x0C0E,
        last: 0x0C10,
    },
    BmpRange {
        first: 0x0C12,
        last: 0x0C28,
    },
    BmpRange {
        first: 0x0C2A,
        last: 0x0C33,
    },
    BmpRange {
        first: 0x0C35,
        last: 0x0C39,
    },
    BmpRange {
        first: 0x0C3E,
        last: 0x0C44,
    },
    BmpRange {
        first: 0x0C46,
        last: 0x0C48,
    },
    BmpRange {
        first: 0x0C4A,
        last: 0x0C4D,
    },
    BmpRange {
        first: 0x0C60,
        last: 0x0C61,
    },
    BmpRange {
        first: 0x0C66,
        last: 0x0C6F,
    },
    BmpRange {
        first: 0x0C82,
        last: 0x0C83,
    },
    BmpRange {
        first: 0x0C85,
        last: 0x0C8C,
    },
    BmpRange {
        first: 0x0C8E,
        last: 0x0C90,
    },
    BmpRange {
        first: 0x0C92,
        last: 0x0CA8,
    },
    BmpRange {
        first: 0x0CAA,
        last: 0x0CB3,
    },
    BmpRange {
        first: 0x0CB5,
        last: 0x0CB9,
    },
    BmpRange {
        first: 0x0CBE,
        last: 0x0CC4,
    },
    BmpRange {
        first: 0x0CC6,
        last: 0x0CC8,
    },
    BmpRange {
        first: 0x0CCA,
        last: 0x0CCD,
    },
    BmpRange {
        first: 0x0CDE,
        last: 0x0CDE,
    },
    BmpRange {
        first: 0x0CE0,
        last: 0x0CE1,
    },
    BmpRange {
        first: 0x0CE6,
        last: 0x0CEF,
    },
    BmpRange {
        first: 0x0D02,
        last: 0x0D03,
    },
    BmpRange {
        first: 0x0D05,
        last: 0x0D0C,
    },
    BmpRange {
        first: 0x0D0E,
        last: 0x0D10,
    },
    BmpRange {
        first: 0x0D12,
        last: 0x0D28,
    },
    BmpRange {
        first: 0x0D2A,
        last: 0x0D39,
    },
    BmpRange {
        first: 0x0D3E,
        last: 0x0D43,
    },
    BmpRange {
        first: 0x0D46,
        last: 0x0D48,
    },
    BmpRange {
        first: 0x0D4A,
        last: 0x0D4D,
    },
    BmpRange {
        first: 0x0D60,
        last: 0x0D61,
    },
    BmpRange {
        first: 0x0D66,
        last: 0x0D6F,
    },
    BmpRange {
        first: 0x0E01,
        last: 0x0E3A,
    },
    BmpRange {
        first: 0x0E40,
        last: 0x0E5B,
    },
    BmpRange {
        first: 0x0E81,
        last: 0x0E82,
    },
    BmpRange {
        first: 0x0E84,
        last: 0x0E84,
    },
    BmpRange {
        first: 0x0E87,
        last: 0x0E88,
    },
    BmpRange {
        first: 0x0E8A,
        last: 0x0E8A,
    },
    BmpRange {
        first: 0x0E8D,
        last: 0x0E8D,
    },
    BmpRange {
        first: 0x0E94,
        last: 0x0E97,
    },
    BmpRange {
        first: 0x0E99,
        last: 0x0E9F,
    },
    BmpRange {
        first: 0x0EA1,
        last: 0x0EA3,
    },
    BmpRange {
        first: 0x0EA5,
        last: 0x0EA5,
    },
    BmpRange {
        first: 0x0EA7,
        last: 0x0EA7,
    },
    BmpRange {
        first: 0x0EAA,
        last: 0x0EAB,
    },
    BmpRange {
        first: 0x0EAD,
        last: 0x0EAE,
    },
    BmpRange {
        first: 0x0EB0,
        last: 0x0EB9,
    },
    BmpRange {
        first: 0x0EBB,
        last: 0x0EBD,
    },
    BmpRange {
        first: 0x0EC0,
        last: 0x0EC4,
    },
    BmpRange {
        first: 0x0EC6,
        last: 0x0EC6,
    },
    BmpRange {
        first: 0x0EC8,
        last: 0x0ECD,
    },
    BmpRange {
        first: 0x0ED0,
        last: 0x0ED9,
    },
    BmpRange {
        first: 0x0EDC,
        last: 0x0EDD,
    },
    BmpRange {
        first: 0x0F00,
        last: 0x0F00,
    },
    BmpRange {
        first: 0x0F18,
        last: 0x0F19,
    },
    BmpRange {
        first: 0x0F20,
        last: 0x0F33,
    },
    BmpRange {
        first: 0x0F35,
        last: 0x0F35,
    },
    BmpRange {
        first: 0x0F37,
        last: 0x0F37,
    },
    BmpRange {
        first: 0x0F39,
        last: 0x0F39,
    },
    BmpRange {
        first: 0x0F3E,
        last: 0x0F47,
    },
    BmpRange {
        first: 0x0F49,
        last: 0x0F69,
    },
    BmpRange {
        first: 0x0F71,
        last: 0x0F84,
    },
    BmpRange {
        first: 0x0F86,
        last: 0x0F8B,
    },
    BmpRange {
        first: 0x0F90,
        last: 0x0F95,
    },
    BmpRange {
        first: 0x0F97,
        last: 0x0F97,
    },
    BmpRange {
        first: 0x0F99,
        last: 0x0FAD,
    },
    BmpRange {
        first: 0x0FB1,
        last: 0x0FB7,
    },
    BmpRange {
        first: 0x0FB9,
        last: 0x0FB9,
    },
    BmpRange {
        first: 0x10A0,
        last: 0x10C5,
    },
    BmpRange {
        first: 0x10D0,
        last: 0x10F6,
    },
    BmpRange {
        first: 0x1E00,
        last: 0x1E9B,
    },
    BmpRange {
        first: 0x1EA0,
        last: 0x1EF9,
    },
    BmpRange {
        first: 0x1F00,
        last: 0x1F15,
    },
    BmpRange {
        first: 0x1F18,
        last: 0x1F1D,
    },
    BmpRange {
        first: 0x1F20,
        last: 0x1F45,
    },
    BmpRange {
        first: 0x1F48,
        last: 0x1F4D,
    },
    BmpRange {
        first: 0x1F50,
        last: 0x1F57,
    },
    BmpRange {
        first: 0x1F59,
        last: 0x1F59,
    },
    BmpRange {
        first: 0x1F5B,
        last: 0x1F5B,
    },
    BmpRange {
        first: 0x1F5D,
        last: 0x1F5D,
    },
    BmpRange {
        first: 0x1F5F,
        last: 0x1F7D,
    },
    BmpRange {
        first: 0x1F80,
        last: 0x1FB4,
    },
    BmpRange {
        first: 0x1FB6,
        last: 0x1FBC,
    },
    BmpRange {
        first: 0x1FBE,
        last: 0x1FBE,
    },
    BmpRange {
        first: 0x1FC2,
        last: 0x1FC4,
    },
    BmpRange {
        first: 0x1FC6,
        last: 0x1FCC,
    },
    BmpRange {
        first: 0x1FD0,
        last: 0x1FD3,
    },
    BmpRange {
        first: 0x1FD6,
        last: 0x1FDB,
    },
    BmpRange {
        first: 0x1FE0,
        last: 0x1FEC,
    },
    BmpRange {
        first: 0x1FF2,
        last: 0x1FF4,
    },
    BmpRange {
        first: 0x1FF6,
        last: 0x1FFC,
    },
    BmpRange {
        first: 0x203F,
        last: 0x2040,
    },
    BmpRange {
        first: 0x207F,
        last: 0x207F,
    },
    BmpRange {
        first: 0x2102,
        last: 0x2102,
    },
    BmpRange {
        first: 0x2107,
        last: 0x2107,
    },
    BmpRange {
        first: 0x210A,
        last: 0x2113,
    },
    BmpRange {
        first: 0x2115,
        last: 0x2115,
    },
    BmpRange {
        first: 0x2118,
        last: 0x211D,
    },
    BmpRange {
        first: 0x2124,
        last: 0x2124,
    },
    BmpRange {
        first: 0x2126,
        last: 0x2126,
    },
    BmpRange {
        first: 0x2128,
        last: 0x2128,
    },
    BmpRange {
        first: 0x212A,
        last: 0x2131,
    },
    BmpRange {
        first: 0x2133,
        last: 0x2138,
    },
    BmpRange {
        first: 0x2160,
        last: 0x2182,
    },
    BmpRange {
        first: 0x3005,
        last: 0x3007,
    },
    BmpRange {
        first: 0x3021,
        last: 0x3029,
    },
    BmpRange {
        first: 0x3041,
        last: 0x3093,
    },
    BmpRange {
        first: 0x309B,
        last: 0x309C,
    },
    BmpRange {
        first: 0x30A1,
        last: 0x30F6,
    },
    BmpRange {
        first: 0x30FB,
        last: 0x30FC,
    },
    BmpRange {
        first: 0x3105,
        last: 0x312C,
    },
    BmpRange {
        first: 0x4E00,
        last: 0x9FA5,
    },
    BmpRange {
        first: 0xAC00,
        last: 0xD7A3,
    },
];

static kC99DigitRanges: [BmpRange; 14] = [
    BmpRange {
        first: 0x0660,
        last: 0x0669,
    },
    BmpRange {
        first: 0x06F0,
        last: 0x06F9,
    },
    BmpRange {
        first: 0x0966,
        last: 0x096F,
    },
    BmpRange {
        first: 0x09E6,
        last: 0x09EF,
    },
    BmpRange {
        first: 0x0A66,
        last: 0x0A6F,
    },
    BmpRange {
        first: 0x0AE6,
        last: 0x0AEF,
    },
    BmpRange {
        first: 0x0B66,
        last: 0x0B6F,
    },
    BmpRange {
        first: 0x0BE7,
        last: 0x0BEF,
    },
    BmpRange {
        first: 0x0C66,
        last: 0x0C6F,
    },
    BmpRange {
        first: 0x0CE6,
        last: 0x0CEF,
    },
    BmpRange {
        first: 0x0D66,
        last: 0x0D6F,
    },
    BmpRange {
        first: 0x0E50,
        last: 0x0E59,
    },
    BmpRange {
        first: 0x0ED0,
        last: 0x0ED9,
    },
    BmpRange {
        first: 0x0F20,
        last: 0x0F33,
    },
];

fn InSortedRanges<T: Copy + Into<i32>, const N: usize>(
    ranges: &[CodePointRange<T>; N],
    c: i32,
) -> bool {
    let end = N;
    let found = crate::compat::algorithm::lower_bound(ranges, &c, &|range, value| {
        range.last.into() < *value
    });
    found != end && ranges[found].first.into() <= c
}

pub fn IsAnnexE1Allowed(c: i32) -> bool {
    InSortedRanges(&kAnnexE1AllowedRanges, c)
}

pub fn IsAnnexE2DisallowedInitially(c: i32) -> bool {
    InSortedRanges(&kAnnexE2DisallowedInitiallyRanges, c)
}

pub fn IsC99IdentifierCharacter(c: i32, initial: bool) -> bool {
    c <= 0xFFFF
        && InSortedRanges(&kC99AllowedRanges, c)
        && (!initial || !InSortedRanges(&kC99DigitRanges, c))
}

pub fn IsBasicSourceCharacter(c: i32) -> bool {
    if c == b'\t' as i32 || c == 0x0B || c == 0x0C || c == b'\n' as i32 {
        return true;
    }
    (0x20..=0x7E).contains(&c) && c != b'$' as i32 && c != b'@' as i32 && c != b'`' as i32
}
