use crate::domain::same_name;

/// The choice with this name.  The names are not case sensitive, and spaces and
/// underscores in them make no difference.
pub fn find_choice<T: Copy>(text: &str, choices: &[(&str, T)]) -> Option<T> {
    choices.iter().find(|(name, _)| same_name(text, name)).map(|&(_, choice)| choice)
}

/// A flag with its name.
#[derive(Clone, Copy)]
pub struct FlagName<T>(
    pub &'static str,
    pub T,
    /// False if the flag means the opposite of its name.
    pub bool,
);

/// What the name of a flag asks for.
#[derive(Clone, Copy)]
pub enum FlagChange<T> {
    Set(T),
    Clear(T),
    /// `USER_`: the user decides.
    LeaveToUser(T),
}

/// Finds a flag.  Its name can start with `ENABLE_`, or with `NO_`, `NOT_` or
/// `DISABLE_` for the opposite (`DDF_MainCheckSpecialFlag` with `allow_prefixes`).
pub fn find_flag<T: Copy>(text: &str, flags: &[FlagName<T>]) -> Option<FlagChange<T>> {
    let prefixes =
        [("", true), ("ENABLE_", true), ("NO_", false), ("NOT_", false), ("DISABLE_", false)];
    prefixes.into_iter().find_map(|(prefix, on)| {
        let &FlagName(_, flag, positive) = flag_with_prefix(text, prefix, flags)?;
        Some(if on == positive { FlagChange::Set(flag) } else { FlagChange::Clear(flag) })
    })
}

/// As [`find_flag`], and the name can also start with `USER_` (`allow_user`).
pub fn find_user_flag<T: Copy>(text: &str, flags: &[FlagName<T>]) -> Option<FlagChange<T>> {
    find_flag(text, flags).or_else(|| {
        let &FlagName(_, flag, _) = flag_with_prefix(text, "USER_", flags)?;
        Some(FlagChange::LeaveToUser(flag))
    })
}

/// `FindSpecialFlag`
fn flag_with_prefix<'a, T>(
    text: &str,
    prefix: &str,
    flags: &'a [FlagName<T>],
) -> Option<&'a FlagName<T>> {
    flags.iter().find(|FlagName(name, ..)| same_name(text, &format!("{prefix}{name}")))
}
