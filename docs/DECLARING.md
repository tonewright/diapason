# Declaring capabilities

**Status:** built, 2027-01-01. How an application names what it offers, and how it changes that without breaking the tools that use it.

These are recommendations. Diapason checks only the [matching rules](MATCHING.md).

## Choose what counts as one capability

Declare something a tool can ask for and use on its own, such as reading a project or
exporting a picture. Two tests help:

- **Could a tool need this and nothing else?** If not, join it with what it always needs.
- **Would a change to one part of it break tools that use only the other parts?** If so,
  split it.

Leave your application's version out. Leave out counters that go up when your own
processing changes, such as a cache or build number. A tool cannot act on them, and would
stop working each time they move.

## Name it

Start with a name you control, then say what it does: `example.editor.project.read`. The
owner of the name decides what its revisions mean. Names are compared exactly, so
`project.read` and `Project.read` are two capabilities.

## Change it

| You changed | Do this |
| :--- | :--- |
| How it works inside, and callers see no difference | Nothing |
| Something callers may ignore, such as an added optional field | Nothing, if the revision already told them to ignore what they do not know |
| What callers send, receive or can rely on | Add a revision |
| What it is for | Declare a new capability |

A published revision keeps its meaning. Never reuse a number, even one you have withdrawn.

## Keep old tools working

Offer the old revision beside the new one for as long as you can still serve it. Say an
application adds revision 2 of its project reader:

| Release | Offers | A tool that accepts 1 | A tool that accepts 1 and 2 |
| :--- | :--- | :--- | :--- |
| Before | 1 | 1 | 1 |
| Now | 1, 2 | 1 | 1 or 2 |
| Later | 2 | No common revision | 2 |

Announce the last step before you take it. Offer a revision only if the running program
can serve it, and accept one only if your tool has been tested with it.

If some revisions work only together, see
[When revisions depend on each other](../API.md#when-revisions-depend-on-each-other).

## Say what each revision means

Diapason compares numbers and keeps no list of capabilities. Publish one with your
application: the name, what each revision promises, how it fails, and since when it has
been offered. A tool's author needs that list to know which numbers to accept.
