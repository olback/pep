use pep::PeFile;

fn main() {
    let test_file = std::fs::read("test/test_x86.exe").unwrap();

    let pe_file = PeFile::new(&test_file).unwrap();
    println!("{:#?}", pe_file);

    for section in pe_file.sections_iter() {
        println!("{:#?}", section);
    }
}
