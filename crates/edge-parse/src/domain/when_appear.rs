use edge_core::domain::WhenAppear;

/// The skill levels and kinds of games in which something exists
/// (`DDF_MainGetWhenAppear`).  `None` if it contains a bad range.
///
/// ```text
/// Syntax:  [ '!' ]  [ SKILL ]  ':'  [ NETMODE ]
///
/// SKILL = digit { ':' digit }  |  digit '-' digit.
///
/// NETMODE = 'sp'  |  'coop'  |  'dm'.
/// ```
///
/// When no skill was specified, it's as though all were specified.
/// Same for the netmode.
///
/// -AJA- 2004/10/28: Dodgy-est crap ever, now with ranges and negation.
pub fn read_when_appear(text: &str) -> Option<WhenAppear> {
    const SKILLS: [WhenAppear; 5] = [
        WhenAppear::SKILL_LEVEL_1,
        WhenAppear::SKILL_LEVEL_2,
        WhenAppear::SKILL_LEVEL_3,
        WhenAppear::SKILL_LEVEL_4,
        WhenAppear::SKILL_LEVEL_5,
    ];
    let mut result = WhenAppear::NONE;

    let bytes = text.as_bytes();
    if let Some(dash) = text.find('-') {
        let first = dash.checked_sub(1).map(|i| bytes[i])?;
        let last = *bytes.get(dash + 1)?;
        let skills = b'1'..=b'5';
        if !skills.contains(&first) || !skills.contains(&last) || first > last {
            return None;
        }
        for skill in first..=last {
            result.set(SKILLS[usize::from(skill - b'1')], true);
        }
    } else {
        for (skill, digit) in SKILLS.into_iter().zip('1'..='5') {
            result.set(skill, text.contains(digit));
        }
    }

    // Like C++, this accepts `sp` and `SP`, but not `Sp`.
    let contains = |upper: &str, lower: &str| text.contains(upper) || text.contains(lower);
    result.set(WhenAppear::SINGLE, contains("SP", "sp"));
    result.set(WhenAppear::COOP, contains("COOP", "coop"));
    result.set(WhenAppear::DEATH_MATCH, contains("DM", "dm"));

    // allow more human readable strings...
    if text.starts_with('!') {
        for flag in SKILLS {
            result.set(flag, !result.contains(flag));
        }
        for flag in [WhenAppear::SINGLE, WhenAppear::COOP, WhenAppear::DEATH_MATCH] {
            result.set(flag, !result.contains(flag));
        }
    }
    for all in [WhenAppear::SKILL_BITS, WhenAppear::NET_BITS] {
        if !result.intersects(all) {
            result.set(all, true);
        }
    }
    Some(result)
}
