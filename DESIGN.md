# Voga design direction

Status: approved by the owner on 2026-11-11. Taken from what Voga already is (its mark, its name, its purpose), not invented.

## Identity

Voga lets a citizen check what is done with public money and what public figures promise, say and do, straight from official records. It is a public-interest tool, not a news outlet and not a campaign: it never accuses, it shows the record and the arithmetic.

Personality: sober, exact, calm, on the citizen's side. The interface should read like a well-kept public ledger: numbers first, sources always one tap away, no alarm unless a record calls for it.

Dial: ENERGY 1 / RHYTHM 2 / MOTION 1.
- ENERGY 1: a public-service tool; trust comes from restraint.
- RHYTHM 2: lists and records stay uniform so they scan; the screen's one decision (the summary figures, a contract's planned vs actual) breaks the rhythm.
- MOTION 1: state changes only (menus, dialogs, tabs). No entrance animations, no loops; the collection status (ThinkingOrb) is the one moving thing, because it marks real work.

## Palette

From the mark (src-tauri/icons/source/voga-mark.svg):

| Role | Light | Dark | Use |
|---|---|---|---|
| Ink (core) | `#13343B` petrol | `#8CC5CF` light petrol | Primary buttons, links, selected tab, active nav, the "settled" budget bar, unread dots |
| Paper (core) | `#FFFFFF` / gray-50 | existing dark neutrals | Surfaces stay neutral |
| Mark cream | `#F3EAD8` | n/a | Only in the mark and launcher icon |
| Accent | `#E9A23B` amber | same | The one deliberate accent: signals to check (their icon and their panel's tint). Never as text on white (2.2:1); signal text uses amber-800 |
| Danger | red-700 | red-300 | Sanctions only |

Rules:
- Blue (Tailwind's default, today on buttons, links, bars, badges and the wizard's progress) gives way to petrol. Petrol is the product's ink; blue says nothing about Voga.
- Amber means "worth a look", nothing else: no amber decoration.
- Green only for an explicit clean result ("no sanctions").

## Typography

Source Sans 3 (bundled, works offline): a humanist sans drawn for interface text, with complete Portuguese diacritics and tabular figures, which the money columns need. One family, weights 400/600/700.
- Money and dates: `tabular-nums`, so columns of values line up.
- Labels in sentence case, untracked. No uppercase tracked captions.
- Phone scale: page title 22 px in the top bar, section title 16 px semibold, body 14 to 16 px, captions 12 px. Nothing under 12 px.
- Android uses the phone's own font (Roboto or the maker's), so Voga reads as one of the phone's apps; the desktop keeps Source Sans 3.

## Layout (phone)

- The screen's job first: a city opens on its summary (money contracted, tenders, budget spent), then the signals, then the detail.
- Cards only where content is a unit (a record, a group of signals); lists inside cards are rows with dividers, not nested cards.
- Touch targets 44 px minimum (the `touch:` variant); the desktop keeps its density.
- Edge to edge on Android: top bar under the status bar, content clear of the navigation bar (`--inset-top`, `--inset-bottom`).
- On Android the components follow Material 3 (the `android:` variant), so nothing reads as a web page: a 64 px top app bar with the up arrow (every page but Home: a city goes up to Home, its other pages to the city, a record or a document back where it came from) and the page's title, the open city's other pages in the overflow menu (⋮), no navigation drawer on a phone, primary tabs with an underline, pill buttons, 56 px outlined text fields, flat outlined cards, opaque menus and dialogs (no frosted glass), a full-screen dialog for forms, snackbars, a press state on what is touched, and Android's back closing what is open before leaving the page.
- Light and dark themes both supported, following the system by default.

## Copy

Brazilian Portuguese, plain and specific. Never an accusation: signals say what the arithmetic shows and that differences have legal reasons. No em dashes, no buzzwords, no emoji.
