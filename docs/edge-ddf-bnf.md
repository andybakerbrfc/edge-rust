# DDF grammar

The syntax of DDF files, as `crates/edge-ddf` reads them. It is the same as in `DDF_MainReadFile` in `cpp/ddf/main.cc`.

RTS files have their own grammar, see [edge-rts-bnf.md](edge-rts-bnf.md).

## Notation

| Notation | Meaning |
|---|---|
| `<name> ::= ...` | A rule |
| `"THINGS"` | Exactly this text. Upper and lower case are the same |
| `"A" ... "Z"` | One of these characters |
| `a \| b` | Either `a` or `b` |
| `( ... )` | A group |
| `a?`, `a*`, `a+` | Optional, any number, at least one |
| `/* ... */` | A rule in words |

`?`, `*` and `+` are not part of the original BNF, but make the rules much shorter.

## Example

```text
<THINGS>

// a monster
[IMP:3001]
SPAWNHEALTH = 60;
SPECIAL     = SOLID, SHOOTABLE;
STATES(IDLE) = TROO:A:10:NORMAL:LOOKOUT,
               TROO:B:10:NORMAL:LOOKOUT;
```

## Step 1: Lexer

`def_lexer.rs` removes everything here, except texts in quotes. The grammar in step 2 does not contain it.

```bnf
<comment>       ::= <line-comment> | <block-comment>
<line-comment>  ::= "//" <line-char>*
<block-comment> ::= "{" (<block-comment> | <comment-char>)* "}"

<define>        ::= "#DEFINE " <define-name> " " <line-char>*
<clear-all>     ::= "#CLEARALL" <line-char>*
<version>       ::= "#VERSION" <space>+ <digit> "." <digit> <digit> <line-char>*

<define-name>   ::= /* any characters except a space */
<line-char>     ::= /* any character except a line end */
<comment-char>  ::= /* any character except "{" and "}" */
<space>         ::= /* space, tab, line end, carriage return, form feed or vertical tab */
```

- **White space** has no meaning outside of texts in quotes, not even between two words: `FA ST` is the same as `FAST`.
- **`//` in a block comment** has no meaning. The comment ends at the next `}`, even if it is after a `//`.
- **Directives can be anywhere,** even in block comments and texts in quotes, but not after `//`. `#CLEARALL` and `#VERSION` must be at the start of a line, which cannot be the first one, and before the first entry.
- **`#DEFINE`** gives a name to a value, for the rest of the file. A field value which consists only of this name is replaced. The same name cannot be defined twice.
- **A `#DEFINE` inside a name or value** removes what was read of it before.

Two old bugs are kept: the [version number](observed-bugs.md#6-version-in-ddf-files-is-calculated-wrongly) is calculated wrongly, and a [backslash in a `#DEFINE`](observed-bugs.md#7-a-backslash-makes-a-ddf-define-swallow-the-rest-of-the-file) makes the value contain the rest of the file.

## Step 2: Parser

`def_parser.rs` has one method for each of the larger rules. Spaces between the parts below are only there for the reader.

```bnf
<file>        ::= (<marker> <entry>*)?
<marker>      ::= "<" <kind> ">"
<kind>        ::= "ANIMATIONS" | "ATTACKS" | "COLOURMAPS" | "FONTS"
                | "GAMES" | "IMAGES" | "LANGUAGES" | "LEVELS"
                | "LINES" | "PLAYLISTS" | "SECTORS" | "SOUNDS"
                | "STYLES" | "SWITCHES" | "THINGS" | "WEAPONS"

<entry>       ::= "[" <entry-name> "]" <field>*
<entry-name>  ::= "++"? <name-char>*
<name-char>   ::= <letter> | <digit> | "_" | ":" | "+"

<field>       ::= <field-name> "=" <values> ";"
<field-name>  ::= <field-char>+
<field-char>  ::= <letter> | <digit> | "_" | "." | "(" | ")"

<values>      ::= <value> ("," <value>)*
<value>       ::= <value-part>*
<value-part>  ::= <value-char> | <brackets> | <text>
<brackets>    ::= "(" (<value-part> | ",")* ")"
<value-char>  ::= <letter> | <digit>
                | "_" | "-" | ":" | "." | "[" | "]" | "\" | "!"
                | "#" | "%" | "+" | "@" | "?"

<text>        ::= '"' (<escape> | <text-char>)* '"'
<escape>      ::= "\" <any-char>
<text-char>   ::= /* any character except a quote, a backslash and a line end */
<any-char>    ::= /* any character */

<letter>      ::= "A" ... "Z"
<digit>       ::= "0" ... "9"
```

- **`++` before a name** extends an existing entry. Without it, the entry is a new one or replaces one with the same name.
- **Names and values become upper case,** except texts in quotes.
- **Commas in brackets** belong to the value: `A(1,2)` is one value.
- **A text in quotes** can be a part of a value. The quotes are removed. `\n` is a line end, and a backslash before any other character is removed.

## Mistakes which are tolerated

The rules above describe files without mistakes. These are accepted too:

| Mistake | What happens | Message |
|---|---|---|
| Other characters between the marker and the first entry, or in the name of an entry or field | They are ignored | None |
| The file ends in the name of a field | The name is lost | None |
| `;` after a field name, without `=` | It is ignored, so the name becomes the start of the next one: `A; B=1;` is `AB=1;` | Warning |
| Another visible character in a value, such as `$` | It is ignored | Warning |
| A line end in a text | It is ignored | Warning |
| The file ends in the values of a field | The last value is lost | Warning |

`-` is one of the characters which are ignored in a name: `[TEX:A-BRICK1]` is the same as `[TEX:ABRICK1]`, see [observed bug 10](observed-bugs.md#10-hyphens-in-the-names-of-ddf-entries-are-ignored).

In strict mode, each warning is an error. All other mistakes are always errors.

## Formats of values

For the parser, a value is only a text. What it means depends on the field. `DefService::apply` turns it into a model of `edge-core`, so far for sounds, animations, switches and playlists. These are the most common formats, after removing white space:

```bnf
<number>   ::= ("+" | "-")? <digit>+
<decimal>  ::= ("+" | "-")? <digit>+ ("." <digit>*)?
<boolean>  ::= "TRUE" | "FALSE" | "1" | "0"
<percent>  ::= <digit>+ ("." <digit>*)? "%"
<time>     ::= <decimal> | <number> "T" | "MAXT"
<colour>   ::= "NONE" | "#" <hex> <hex> <hex> <hex> <hex> <hex>
<hex>      ::= <digit> | "A" ... "F"

<state>    ::= <frame> | <redirect>
<frame>    ::= <sprite> ":" <image> ":" <number> ":" <light> ":" <action>?
<sprite>   ::= <word-char> <word-char> <word-char> <word-char>
<image>    ::= "A" ... "Z" | "[" | "\" | "]" | "@" <word-char>+
<light>    ::= "NORMAL" | "BRIGHT" | "LIT" <digit>+
<action>   ::= <word-char>+ ("(" <argument> ")")?
<redirect> ::= "#" <word-char>+ (":" <digit>+)?

<word-char> ::= <letter> | <digit> | "_"
<argument>  ::= /* depends on the action */
```

- **`<number>`** can also be hexadecimal, such as `0x1F`. A number which starts with `0` is octal: `010` is 8.
- **`<decimal>`** can also be hexadecimal, such as `0x1F` or `0x1.8P3`, which is 1.5 doubled three times. It is never octal: `010` is 10. `INF` (infinite) and `NAN` (not a number) are accepted too.
- **`<time>`** is in seconds, or in tics (1/35 seconds) with a `T`.
- **`<image>`** with `@` is a frame of a model.
- **`#REMOVE`** removes the object. Other redirects continue at the state with this name.
