pub struct SectionHeaderIterator<'a> {
    pub(crate) pe_file: &'a crate::PeFile<'a>,
    pub(crate) current_index: usize,
}
impl<'a> Iterator for SectionHeaderIterator<'a> {
    type Item = crate::PeResult<crate::SectionHeader>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current_index >= self.pe_file.coff_header.number_of_sections as usize {
            return None;
        }

        let result = self.pe_file.section_header(self.current_index);
        self.current_index += 1;
        Some(result)
    }
}
