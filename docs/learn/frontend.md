# The page, for an interview

## Why no framework

The page is one list, three filters, a map and a saved list, built from one file
that does not change while you look at it. Plain TypeScript and the DOM cover
that with no framework to download, learn or keep updated: the script is about
15 KB compressed, and the only runtime dependency is the font.

**When React would be the better choice:** many parts of the screen editing the
same data, forms with validation, data arriving live, or several people working
on many screens. Here the cost of going without is visible in
[leads-screen.ts](../../web/src/ui/leads-screen.ts), which rebuilds its rows and
then has to put focus back by hand. A framework that updates only what changed
does that for you.

## How state flows

One direction: an event changes the state, then `render()` redraws from it.

1. [app.ts](../../web/src/app.ts) holds the data file, the filters and the sort
   order in one `state` object. The chosen project belongs to
   [detail.ts](../../web/src/detail.ts), and saved leads to
   [saved-leads.ts](../../web/src/saved-leads.ts), which writes through the lead
   store.
2. Rules are pure functions in [web/src/logic](../../web/src/logic): filter, sort,
   count, date and cost text, lead status, pin positions. They never touch the
   page, so [the unit tests](../../web/test) run without a browser.
3. [web/src/ui](../../web/src/ui) turns results into elements. Data only ever
   becomes text, never HTML, so a filing cannot inject markup.

The data is checked on arrival ([check-file.ts](../../web/src/logic/check-file.ts)).
It repeats the schema's rules by hand, and a test feeds both the same broken
files so they cannot drift.

## Why saved leads live on the device

No server means no accounts, no personal data to protect and no running cost.
The price: leads do not follow you to another device, clearing the browser
deletes them, and nobody can restore them. Storage can also be blocked, full or
damaged, so [lead-store.ts](../../web/src/data/lead-store.ts) falls back to
memory and says so. Each lead keeps a copy of the project, so it still reads
sensibly after the filing leaves the data.

## How accessibility was tested

- An automated scan (axe) of each main screen at 390 and 1,360 px:
  [phone-and-access.spec.ts](../../web/e2e/phone-and-access.spec.ts).
- Scripted checks for what a scanner misses: Tab order and visible focus, focus
  returning when a detail closes, spoken announcements, 44 px buttons and no
  sideways scrolling.
- The same tests were run once in Firefox (all passed) and WebKit, the engine of
  Safari. Safari does not focus a button when it is clicked, and skips links on
  Tab by default, so tests that expect either fail there.
- Not done yet: a real screen reader (VoiceOver, TalkBack) on a real phone.
  Automated scans find only some problems.

## A question worth practising

*Counties near New York City are a few pixels apart on a phone. How are the map
pins tappable?* [map-layout.ts](../../web/src/logic/map-layout.ts) puts each
44 px pin in the free spot nearest its county and draws a line back. It is a
greedy search: simple and predictable, but with a project in every county the
lines get long. The list gives the same information either way.
