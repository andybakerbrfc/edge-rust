# RTS grammar

The syntax of RTS files, as `crates/edge-rts` reads them. It is the same as in the original `cpp/src/rad_pars.cc`, which is deleted now.

DDF files have their own grammar, see [edge-ddf-bnf.md](edge-ddf-bnf.md).

## Notation

| Notation | Meaning |
|---|---|
| `<name> ::= ...` | A rule |
| `"TIP"` | Exactly this word |
| `"A" ... "Z"` | One of these characters |
| `a \| b` | Either `a` or `b` |
| `( ... )` | A group |
| `a?`, `a*`, `a+` | Optional, any number, at least one |
| `/* ... */` | A rule in words |

`?`, `*` and `+` are not part of the original BNF, but make the rules much shorter.

## Example

```text
START_MAP E1M1
  RADIUS_TRIGGER 1056 -3616 128
    NAME welcome                    // a comment
    TIP "Welcome to the hangar!" 4
    WAIT 5
    SPAWNTHING IMP 1200 -3500 90
  END_RADIUS_TRIGGER
END_MAP
```

## Step 1: Lines and words

Each line is one command. `line_reader.rs` splits the text into lines, and `tokens.rs` splits a line into words.

```bnf
<line>       ::= <space>* (<word> <space>*)* <comment>?
<word>       ::= <text> | <expression> | <plain-word>
<text>       ::= '"' <text-char>* '"'
<expression> ::= "(" (<expression> | <expr-char>)* ")"
<plain-word> ::= <word-start> <word-char>*
<comment>    ::= (";" | "//") <any-char>*

<word-start> ::= /* any character except a space, ";", ")", "(", a quote, and "//" */
<word-char>  ::= /* any character except a space, ";", and "//" */
<text-char>  ::= /* any character except a quote */
<expr-char>  ::= /* any character except ";", "(", ")", and "//" */
<any-char>   ::= /* any character */
<space>      ::= /* space, tab, form feed or vertical tab */
```

- **A backslash at the end of a line** continues it on the next one.
- **Limits:** 2,046 characters in a line, and 16 words including the command.
- **Quotes in an expression** have no special meaning, so brackets in them count too.
- **Defines.** Each word which was defined by `#DEFINE` is replaced, even in another `#DEFINE`. See [observed bug 8](observed-bugs.md#8-an-rts-define-cannot-be-changed-or-forgotten).

## Step 2: Blocks

From here on, the words are the smallest parts. `rad_script_parser.rs` checks these rules. Upper and lower case, spaces and underscores make no difference in the names of commands: `START_MAP` and `StartMap` are the same.

```bnf
<file>        ::= (<version> | <define> | <clear-all> | <map>)*
<version>     ::= "#VERSION" <number>
<define>      ::= "#DEFINE" <name> <any-word>
<clear-all>   ::= "#CLEARALL"

<map>         ::= "START_MAP" <map-name> (<trigger> | <define>)* "END_MAP"
<map-name>    ::= "ALL" | <name>

<trigger>     ::= (<radius> | <rect>) (<property> | <action> | <define>)* "END_RADIUS_TRIGGER"
<radius>      ::= "RADIUS_TRIGGER" <x> <y> <size> (<low-z> <high-z>)?
<rect>        ::= "RECT_TRIGGER" <x> <y> <x> <y> (<low-z> <high-z>)?
```

- **`#VERSION`** must be before the first map.
- **`START_MAP`** replaces all scripts of the same map in earlier files, and earlier in the same file. Scripts for `ALL` are only removed by `#CLEARALL`.
- **Tolerated with a warning:** unknown commands, which are skipped, and too many parameters. In strict mode, both are errors.

## Step 3: Commands

`edge-rts` checks the names and the number of parameters first, see `command_table.rs`. `script_builder.rs` then reads the properties, and `action_reader.rs` the actions. The result is a `RadScript` of `edge-core`.

### Properties

```bnf
<property> ::= "NAME" <name>
             | "TAG" <integer>
             | "WHEN_APPEAR" <when-appear>
             | "WHEN_PLAYER_NUM" <integer> <integer>?
             | "NET_MODE" <any-word> <any-word>?
             | "TAGGED_REPEATABLE" (<integer> <time>?)?
             | "TAGGED_USE"
             | "TAGGED_INDEPENDENT"
             | "TAGGED_IMMEDIATE"
             | "TAGGED_PLAYER_SPECIFIC"
             | "TAGGED_DISABLED"
             | "TAGGED_PATH" <name>
             | "PATH_EVENT" <label>
             | "ONDEATH" <thing> <integer>?
             | "ONHEIGHT" <low-z> <high-z> <integer>?
             | "ONCEILINGHEIGHT" <low-z> <high-z> <integer>?
             | "ONCONDITION" <condition>
```

`NET_MODE` and `TAGGED_PLAYER_SPECIFIC` are ignored.

### Actions

```bnf
<action>   ::= <tip> | <player> | <spawn> | <sector> | <flow> | <menu>

<tip>      ::= "TIP" <text> (<time> <boolean>?)?
             | "TIP_LDF" <name> (<time> <boolean>?)?
             | "TIP_GRAPHIC" <name> (<time> (<boolean> <scale>?)?)?
             | "TIP_SLOT" <integer>
             | "TIP_SET_POS" <percent> <percent> <time>?
             | "TIP_SET_COLOUR" <name> <time>?
             | "TIP_SET_TRANS" <percent> <time>?
             | "TIP_SET_ALIGN" ("CENTRE" | "CENTER" | "LEFT")

<player>   ::= "EXITLEVEL" <time>?
             | "SECRETEXIT" <time>?
             | "GOTOMAP" <name> "SKIP_ALL"?
             | "HUB_EXIT" <name> <integer>
             | "SKILL" <integer> <boolean> <boolean>
             | "HEALPLAYER" <number> <number>?
             | "DAMAGEPLAYER" <number>
             | "GIVEARMOUR" <armour> <number> <number>?
             | "GIVE_BENEFIT" <benefit>
             | "LOSE_BENEFIT" <benefit>
             | "PLAYSOUND" <name> (<x> <y> <z>?)?
             | "PLAYSOUND_BOSSMAN" <name> (<x> <y> <z>?)?
             | "KILLSOUND"
             | "CHANGE_MUSIC" <integer>

<spawn>    ::= "SPAWNTHING" <place>
             | "SPAWNTHING_AMBUSH" <place>
             | "SPAWNTHING_FLASH" <place>
             | "DAMAGE_MONSTERS" <thing-or-any> <number> <tag-option>?
             | "THING_EVENT" <thing-or-any> <label> <tag-option>?
<place>    ::= <thing> (<x> <y> (<angle> (<z> <slope>?)?)? | <angle>)? <spawn-option>*

<sector>   ::= "MOVE_SECTOR" <integer> <number> <surface> "ABSOLUTE"?
             | "SECTORV" <integer> <number> <surface>
             | "LIGHT_SECTOR" <integer> <number> "ABSOLUTE"?
             | "SECTORL" <integer> <number>
             | "ACTIVATE_LINETYPE" <integer> <integer>
             | "UNBLOCK_LINES" <integer>
             | "BLOCK_LINES" <integer>
             | "CHANGE_TEX" <surface-part> <name> (<integer> <integer>?)?

<flow>     ::= "ENABLE_SCRIPT" <name>
             | "DISABLE_SCRIPT" <name>
             | "ENABLE_TAGGED" <integer>
             | "DISABLE_TAGGED" <integer>
             | "WAIT" <time>
             | "WAIT_UNTIL_DEAD" <thing>+
             | "LABEL" <name>
             | "JUMP" <name> <percent>?
             | "SLEEP"
             | "RETRIGGER"

<menu>     ::= "SHOW_MENU" <text-or-name>+
             | "SHOW_MENU_LDF" <text-or-name>+
             | "MENU_STYLE" <text-or-name>
             | "JUMP_ON" "MENU" <name>+
```

- **`SHOW_MENU`** has a title and up to 9 options. `JUMP_ON` has up to 9 labels, and `WAIT_UNTIL_DEAD` up to 10 things.
- **`DAMAGE_MONSTERS`** with a `<tag-option>` works, but gives a warning, see [observed bug 9](observed-bugs.md#9-damage_monsters-with-a-tag-gives-a-warning).
- **`SECTORV` and `SECTORL`** are old forms with a sector number instead of a tag.
- **`RETRIGGER`** needs `TAGGED_INDEPENDENT`.

## Step 4: Parameters

Each of these is one word, so there are no spaces inside.

```bnf
<integer>      ::= "-"? <digit>+
<number>       ::= ("-" | "+")? <digit>+ ("." <digit>*)?
<percent>      ::= <digit>+ ("." <digit>*)? "%"
<boolean>      ::= "TRUE" | "FALSE" | "1" | "0"
<time>         ::= <number> | <integer> "T" | "MAXT"

<x>            ::= <number>
<y>            ::= <number>
<z>            ::= <number>
<low-z>        ::= <number>
<high-z>       ::= <number>
<size>         ::= <number>
<scale>        ::= <number>
<slope>        ::= <number>
<angle>        ::= <integer>

<thing>        ::= <integer> | <name>
<thing-or-any> ::= "ANY" | <thing>
<label>        ::= <name-char>+ (":" <digit>+)?
<surface>      ::= "FLOOR" | "CEILING" | <boolean>
<surface-part> ::= ("LEFT_" | "RIGHT_") ("UPPER" | "MIDDLE" | "LOWER") | "FLOOR" | "CEILING" | "SKY"
<armour>       ::= "GREEN" | "BLUE" | "PURPLE" | "YELLOW" | "RED"

<tag-option>   ::= "TAG=" <integer>
<spawn-option> ::= <tag-option>
                 | ("X=" | "Y=" | "Z=" | "SLOPE=") <number>
                 | "ANGLE=" <integer>
                 | "WHEN=" <when-appear>

<when-appear>  ::= "!"? <when-part> (":" <when-part>)*
<when-part>    ::= "1" ... "5" ("-" "1" ... "5")? | "SP" | "COOP" | "DM"

<condition>    ::= "NOT_"? <name-char>+ ("(" <argument> ")")?
<benefit>      ::= <name-char>+ ("(" <argument> ")")?

<text>         ::= '"' <text-char>* '"'
<text-or-name> ::= <text> | <name>
<name>         ::= <any-word>
<name-char>    ::= "A" ... "Z" | "0" ... "9" | "_"
<digit>        ::= "0" ... "9"
<text-char>    ::= /* any character except a quote */
<any-word>     ::= /* any word */
<argument>     ::= /* depends on the name before it, such as HEALTH(20) */
```

- **`<time>`** is in seconds, or in tics (1/35 seconds) with a `T`.
- **`\n` in a text** is a line end.
- **`<when-appear>`** without a skill means all skills, and without a mode all modes. `!` means everything else.
- **`<label>`** with a number starts that many states after the label, where 1 is the label itself.
