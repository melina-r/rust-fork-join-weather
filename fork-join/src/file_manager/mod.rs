pub(crate) mod funcs;

#[derive(Debug)]
pub struct FileParameters {
    pub(crate) path: String,
    pub(crate) size: usize,
    pub(crate) start_byte: u64,
    pub(crate) end_byte: u64,
}