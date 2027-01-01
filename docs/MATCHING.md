**Status:** built, 2027-01-01. Revision matching and portable cases for independent implementations.

# Matching rules

1. An identifier is a nonempty UTF-8 string without Unicode whitespace or control
   characters, as classified by Rust's `char::is_whitespace` and `char::is_control`.
   Equality is exact. Case, punctuation and Unicode normalization are preserved.
2. Each side declares an identifier at most once. Its revision list contains
   one or more distinct unsigned 32-bit integers. Zero is valid.
3. Validate rows in input order. For one row check the identifier, then whether
   it has already occurred, then an empty revision list, then repeated revisions.
   Report the smallest repeated revision if several repeat. Reject the entire
   declaration on the first invalid row.
4. For each requirement, look up its identifier in the offers. An absent identifier
   gives **missing**. An empty intersection gives **disjoint**. Otherwise return
   every number in the intersection in ascending order. Ignore unused valid offers.
5. Produce exactly one result per requirement in ascending UTF-8 byte order.
   The report is satisfied when every result has at least one number. With
   zero requirements the report is satisfied.

## Portable cases

[revisions.tsv](../cases/revisions.tsv) is a UTF-8 table with a header and four
tab-separated columns. Each data row describes one valid comparison.

| Column | Contents |
| --- | --- |
| `name` | Unique case label |
| `required` | Required identifiers and revisions |
| `offered` | Offered identifiers and revisions |
| `outcomes` | Expected ordered results |

A lone `-` means no entries. Otherwise split the column on ASCII spaces and
each entry on its **last** equals sign. Read a comma-separated list of decimal
revisions on the right. Outcomes can also contain `missing` or `disjoint` in
that position. Both line feed and CRLF endings are accepted.

For instance, `a=b=3,4` names the capability `a=b`. The table represents valid
comparisons. The [declaration tests](../tests/declarations.rs) exercise invalid
inputs through the library's constructors.

Applications can encode declarations in their own formats. This table is a test
fixture. It places no requirement on how applications exchange data.
