# `decode(geohash)`

## Signature

`(geohash)`: one positional-or-keyword parameter named `geohash`, with no default.

| Call | Exception and message |
|---|---|
| `decode()` | `TypeError: decode() missing 1 required positional argument: 'geohash'` |
| `decode('a', 'b')` | `TypeError: decode() takes 1 positional argument but 2 were given` |
| `decode(hash='e')` | `TypeError: decode() got an unexpected keyword argument 'hash'` |
| `decode('e', geohash='e')` | `TypeError: decode() got multiple values for argument 'geohash'` |

`decode(geohash='ezs42')` works.

## Return value

A **2-tuple of `str`**: `(latitude_string, longitude_string)`. The exact construction of the
strings is specified in `04-decode-strings.md`. Examples: `decode('ezs42')` →
`('42.6', '-5.6')`, `decode('zzzzzzzzzzzz')` → `('90.', '180.')`, `decode('')` → `('0', '0')`,
`decode('7zzz')` → `('-0', '-0')`.

The numbers inside the strings are always the centre values that `decode_exactly` returns for the
same input, rounded as described in `04`. `decode` raises exactly the errors `decode_exactly`
raises, plus the zero-error `ValueError` described below.

## How the input is consumed

The argument is **iterated** with ordinary Python iteration. Each item is looked up in the
32-entry table `{'0': 0, …, '9': 9, 'b': 10, 'c': 11, …, 'z': 31}`, where the alphabet is
`0123456789bcdefghjkmnpqrstuvwxyz`, using normal dict-key semantics (hash plus equality). Items
are processed in order, 5 bits each, most significant first, alternating axes with **longitude
first** (see `03-decode-exactly.md`). Consequences, all observed:

| Input | Result |
|---|---|
| `str` of valid characters | decoded |
| `str` subclass, `numpy.str_` | decoded like the equal `str` |
| `''`, `[]`, `()`, `b''`, empty iterator, empty set or dict | `('0', '0')`: the whole-world cell |
| list or tuple of 1-char strings, e.g. `['e', 'z']` | decoded like `'ez'` → `('42', '-6')` |
| an iterator or generator such as `iter('ezs42')` | decoded (consumed) |
| a dict | its keys are iterated: `{'e': 1, 'z': 2}` → like `'ez'` |
| **upper case**, e.g. `'EZS42'` | `KeyError('E')`. There is no case folding; `'Ezs42'` → `KeyError('E')`, `'ezS42'` → `KeyError('S')`. |
| `'a'`, `'i'`, `'l'`, `'o'` | `KeyError('a')` and so on |
| whitespace anywhere (`' ezs42'`, `'ezs42 '`, `'ezs42\n'`) | `KeyError(' ')` / `KeyError('\n')`. There is no stripping. |
| other characters (`'-'`, `'é'`, full-width `'ｅ'`, NUL, emoji) | `KeyError(<that char>)` |
| list item that is a multi-char string, e.g. `['ez']` | `KeyError('ez')` |
| list item that is a non-str hashable, e.g. `[1]`, `[None]` | `KeyError(1)` / `KeyError(None)` |
| `bytes` / `bytearray` | iterates ints: `b'ezs42'` → `KeyError(101)` (101 is `ord('e')`) |
| unhashable item, e.g. `[['e']]` | `TypeError`. The message depends on the version (see below). |
| non-iterable: `None`, `123`, `1.5`, `True`, big int | `TypeError: 'NoneType' object is not iterable` (and `'int'`, `'float'`, `'bool'` likewise) |

KeyError details: the exception is the builtin `KeyError` with `args == (item,)`, holding the
offending item itself, not its repr. So `str(e)` is the repr of the item (`"'E'"`, `"' '"`,
`"'\\n'"`, `'101'`, `'None'`), and `repr(e)` is `KeyError('E')`. The **first** invalid item in
iteration order is reported (`'ezs4ai'` → `KeyError('a')`). Items before it have already been
consumed from an iterator, and items **after** it have not: after `decode(it)` with
`it = iter('ezAsz')` raises `KeyError('A')`, `list(it)` is `['s', 'z']`. So items are pulled
one at a time and nothing is read ahead. No other validation happens first; for example, the length is not
checked.

## Lazy errors and ordering

- Errors from the items (KeyError, unhashable TypeError) are raised during the single pass over
  the input, at the first bad item.
- The zero-error `ValueError` (next section) can only happen **after** the whole input has been
  consumed without a KeyError. `'0'*433 + 'A'` raises `KeyError('A')`, not `ValueError`.

## Very long inputs: the zero-error `ValueError`

There is **no length limit**. Each extra character halves the error margins, computed by
repeated binary64 halving (see `03`). The latitude error is 90·2^-(latitude bits) and the
longitude error is 180·2^-(longitude bits). They reach `0.0` through underflow when latitude bits
≥ 1082 or longitude bits ≥ 1083. Both happen first at **length 433**, where 5·433 = 2165 bits
split into 1083 longitude and 1082 latitude bits. From that length on, `decode` raises
**`ValueError`**, because the decimal count cannot be derived from a zero error (it is the error
CPython's `math.log10(0.0)` raises):

| CPython | `str(e)` |
|---|---|
| 3.9, 3.10, 3.11, 3.12, 3.13 | `math domain error` |
| 3.14, 3.15 | `expected a positive input, got 0.0` |

`repr(e)` is `ValueError('<message>')`. Lengths 0 to 432 always succeed (whatever the
characters), and lengths ≥ 433 always raise, because the error depends only on the length.
`decode_exactly` does **not** raise for these lengths; it returns error margins of `0.0`.

A faithful clone should produce the message that matches the running interpreter, e.g. by
checking `sys.version_info >= (3, 14)` or by calling `math.log10(0.0)` and letting it raise.

## Version-dependent messages (complete list)

Only these two messages differ across CPython 3.9 to 3.15. Every other result and message in the
30,301-case golden file is identical on all seven versions.

| Situation | 3.9 to 3.13 | 3.14, 3.15 |
|---|---|---|
| length ≥ 433 (zero error) | `math domain error` | `expected a positive input, got 0.0` |
| unhashable item (e.g. `[['e']]`) | `unhashable type: 'list'` | `cannot use 'list' as a dict key (unhashable type: 'list')` |

Both versions use `TypeError` / `ValueError`. Only the text differs.
