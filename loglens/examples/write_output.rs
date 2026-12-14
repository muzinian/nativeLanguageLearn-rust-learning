use std::io::Write;

fn main() {
    let mut buffer: Vec<u8> = Vec::new();
    write_line(&mut buffer, "retry").expect("write should succeed");
    write_line(&mut buffer, "failed").expect("write should succeed");
    assert_eq!(buffer, b"retry\nfailed\n");
}

fn write_line(output: &mut impl Write, text: &str) -> std::io::Result<()> {
    writeln!(output, "{text}")
}
