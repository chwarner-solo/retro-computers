use mos6502::disassemble;

#[test]
fn disassembles_an_instruction_with_its_length() {
    let cases = [
        ([0xE8, 0x00, 0x00], "INX", 1),
        ([0xA9, 0x42, 0x00], "LDA #$42", 2),
        ([0x4C, 0x00, 0x80], "JMP $8000", 3),
        ([0x20, 0x34, 0x12], "JSR $1234", 3),
        ([0xB1, 0x10, 0x00], "LDA ($10),Y", 2),
        ([0x0A, 0x00, 0x00], "ASL A", 1),
        ([0xD0, 0xFE, 0x00], "BNE $8000", 2),
        ([0x02, 0x00, 0x00], "???", 1),
    ];

    for (bytes, text, len) in cases {
        let line = disassemble(bytes, 0x8000);
        assert_eq!((line.to_string().as_str(), line.len), (text, len));
    }
}
