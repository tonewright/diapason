# Security

An application may pass Diapason a list that came from a program it does not trust. It is
a security bug if such a list makes Diapason panic, hang or report a shared revision that
one side did not declare.

Diapason sets no limit on size. [Limit the input](API.md#ownership-and-cost) before you
decode it. A match says that two programs can work together. It never says that they may,
so check access separately.

Use **Security → Report a vulnerability** on GitHub to report a problem privately. If the
button is unavailable, follow
[Tonewright's reporting instructions](https://github.com/tonewright/.github/blob/main/SECURITY.md).

Include the version and the two lists that show the problem, with made-up names. Fixes
are made on the latest commit of `main`.
