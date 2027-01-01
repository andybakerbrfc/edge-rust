use crate::service::gl_level::GlLevel;

const HEADER_SIZE: usize = 12;

/// The contents of a GWA file: a WAD with only the GL lumps (`WriteWadFile`).
pub(super) fn gwa_file(levels: &[GlLevel]) -> Vec<u8> {
    let mut file = vec![0; HEADER_SIZE];
    let mut directory = Vec::new();
    let mut num_entries: u32 = 0;
    for (name, data) in levels.iter().flat_map(|level| &level.lumps) {
        directory.extend((file.len() as u32).to_le_bytes());
        directory.extend((data.len() as u32).to_le_bytes());
        let mut raw_name = [0; 8];
        raw_name[..name.len()].copy_from_slice(name);
        directory.extend(raw_name);
        num_entries += 1;

        file.extend(data);
        file.resize(file.len().next_multiple_of(4), 0);
    }

    let dir_start = file.len() as u32;
    file[..4].copy_from_slice(b"PWAD");
    file[4..8].copy_from_slice(&num_entries.to_le_bytes());
    file[8..12].copy_from_slice(&dir_start.to_le_bytes());
    file.extend(directory);
    file
}
