//! Unit tests for `src/domain/sound.rs`.

use edge_core::domain::{Sound, SoundId};

/// The names of the sounds which are found.
fn find<'a>(names: &[&'a str], name: &str) -> Vec<&'a str> {
    let sounds: Vec<Sound> = names.iter().map(|name| Sound::new(name.to_string())).collect();
    Sound::find_all(&sounds, name).into_iter().map(|i| names[i]).collect()
}

#[test]
fn a_new_sound_has_full_volume_and_the_lowest_priority() {
    let sound = Sound::new("A".to_owned());
    assert_eq!((sound.priority, sound.singularity), (999, 0));
    assert_eq!((sound.volume, sound.max_distance), (1.0, 4000.0));
    assert!(!sound.looping && !sound.precious);
}

#[test]
fn sounds_are_found_by_name() {
    assert_eq!(find(&["PISTOL", "PISTOL2", "OOF"], "pistol"), ["PISTOL"]);
    assert!(find(&["PISTOL"], "PIST").is_empty());
    assert!(find(&["PIST"], "PISTOL").is_empty());
}

#[test]
fn wildcards_find_several_sounds_with_the_last_one_first() {
    let names = ["POSIT", "POSIT1", "POSIT2", "POSACT", "POSIT12"];
    assert_eq!(find(&names, "POSIT?"), ["POSIT2", "POSIT1", "POSIT"]);
    assert_eq!(find(&names, "POS??T"), ["POSACT"]);
}

#[test]
fn only_eight_characters_count() {
    assert_eq!(find(&["LONGNAME1", "LONGNAME2"], "LONGNAME1"), ["LONGNAME2", "LONGNAME1"]);
}

#[test]
fn underscores_count() {
    assert!(find(&["MY_SOUND"], "MYSOUND").is_empty());
}

#[test]
fn one_of_several_sounds_is_chosen() {
    let names = ["POSIT1", "PISTOL", "POSIT2", "POSIT3"];
    let sounds = names.map(|name| Sound::new(name.to_owned()));
    let choose = |number| Sound::choose(&sounds, "POSIT?", || number);
    // the last one comes first
    assert_eq!([0, 1, 2, 3, 255].map(choose), [3, 2, 0, 3, 3].map(|id| Some(SoundId(id))));
}

/// Each number which is taken changes the later ones, such as those of bots.
#[test]
fn a_number_is_taken_only_if_there_is_a_choice() {
    let sounds = [Sound::new("PISTOL".to_owned())];
    let choose = |name| Sound::choose(&sounds, name, || panic!("took a number"));
    assert_eq!(choose("PISTOL"), Some(SoundId(0)));
    assert_eq!(choose("OOF"), None);
}
