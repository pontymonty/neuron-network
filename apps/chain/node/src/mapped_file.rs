use {
    memmap2::Mmap,
    std::{fs::File, io, path::Path},
};

pub fn mapped_file(path: &Path) -> io::Result<Mmap> {
    let file = File::open(path)?;
    unsafe { Mmap::map(&file) }
}
