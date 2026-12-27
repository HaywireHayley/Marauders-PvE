# Releasing a public test build

The steps for the maintainer, in order. Most of a release going wrong has been the update button: twice in December 2026
players were stuck on an old build, and the updater on their disk can't be fixed from GitHub. So steps 3 and 6 aren't
optional.

## Steps

1. **Sync and notes.** `git fetch upstream --tags`, build from an up to date `master`. `python scripts/changelog_prs.py` lists
   every merged PR the changelog doesn't mention; add the section to CHANGELOG.md. If players on some builds can't update
   by themselves, say so in its first paragraph, with the steps.
2. **Build.** `python tools/release/build_release.py YYYYMMDD.N`: the date, a dot, the running build number (`20261225.69`). The
   number alone (`69`) is refused: builds 63-66 were made like that and never saw an update.
3. **Check the updater in the build.** `python tools/release/check_updater.py --local`. Every line must say `ok`.
4. **Check it in the game.** Copy `release/MaraudersOffline` elsewhere, start it from its own launcher on a throwaway save, and
   try what changed. Build 53 skipped this and broke the F9 menu.
5. **Publish.** One GitHub release on HaywireHayley/Marauders-PvE, tagged exactly `public-test-YYYYMMDD.N`, marked Latest, not a
   pre-release. Upload every file the build printed under "Upload these" to a **draft** first and publish once they are all
   there: the updater reads the release the moment it's live. Never replace a published zip; make a new build number.
6. **Check it as a player gets it.** `python tools/release/check_updater.py`. It runs the updaters from the published zips: the
   new build must say UP TO DATE and the one before it must offer the update, also on a PC without GitHub's root
   certificates. Do this before posting anything.
   - The release after build 69 is the exception: 69's own updater fails the certificate line, and always will. That release's
     notes and Discord post must open with updating by hand for players who see CAN'T CHECK.
7. **Post on Discord**, with the by-hand steps for any build that can't update itself.

## When the update button fails

| Button | What it means | What to do |
| --- | --- | --- |
| UP TO DATE, with a newer build out | `version.txt` without the date (builds 63-66). | Close the launcher, make the line in `version.txt` `public-test-20261211.65`, start it again. |
| CAN'T CHECK | The request to GitHub failed. Builds after 69 say why when the mouse is over the button. | Builds up to 69 don't say: use the command below. |
| UPDATES OFF | "Check for new builds" is off. | Turn it on in PVE SETTINGS. |
| DEV BUILD | No `version.txt`: a checkout, or a folder that lost it. | Install again from the installer zip. |

To see the reason on a build up to 69, the player runs this in a Command Prompt and sends the last line:

    py -c "import urllib.request as u; print(u.urlopen('https://api.github.com').status)"

- `200`: GitHub can be reached now; click the button again.
- `CERTIFICATE_VERIFY_FAILED`: the PC doesn't have the root certificate GitHub uses. Update by hand (below) to a build after
  69, which brings its own list.
- `HTTP Error 403: rate limit exceeded`: 60 requests an hour for each internet address, shared by everyone on the same VPN.
- Anything else (timed out, refused, getaddrinfo): the connection, a firewall or an antivirus.

Updating by hand always works and keeps the saves: close the launcher, download `MaraudersOffline-<build>.zip` from the
[newest release](https://github.com/HaywireHayley/Marauders-PvE/releases/latest) and unzip it over the folder that **contains**
MaraudersOffline, replacing files. The game folder setting stays; the minimap, borderless window and female character boxes, kits
and raid conditions go back to their defaults.

If a second player reports the same thing, reproduce it with the published zip's own `launcher/update.py`, not the one in
the checkout, and add what you learn to the table and to [notes/launcher.md](notes/launcher.md).
