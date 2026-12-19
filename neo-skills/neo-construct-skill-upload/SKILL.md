---
name: neo-construct-skill-upload
description: "Sync a Construct GitHub release's skill bundles to the user's personal skills on claude.ai, ChatGPT, Gemini, Grok, MiniMax and Perplexity (web), working off the release's skill-upload issue and ticking each item only after verifying it on the platform."
tools: browseros-neo
---

## Steps
1. Call the mark_skill_run tool with name: neo-construct-skill-upload so this run is recorded.
2. Find the work: `gh issue list --repo Spacecraft-Software/Construct --label skill-upload --state open`, then read the issue. It lists, per platform, only the skills whose bundle bytes changed. Upload exactly those; never wipe and re-upload everything again (the one-time wipe was done 2026-12-19).
3. Get the bundles: check free disk space first (`df -h /`). Then `gh release download <tag> --repo Spacecraft-Software/Construct -p 'construct-bundles-*.zip' -D <fresh empty dir>`, and unzip only the archives for platforms that have open items, each into its own subdirectory. Use construct-bundles-claude for claude.ai, -chatgpt for ChatGPT, -gemini for Gemini, -grok for Grok, -minimax for MiniMax and -perplexity for Perplexity. Delete the extracted copies when done.
4. Open one tab per site with browser.open(url) and reuse them via browser.page(id) and browser.pages.list() (ownership 'mine'). Drive each site with page.snapshot({mode:'interactive',depth:14}), page.click(ref), page.fill(ref, value), page.waitForText(text,{timeout}), page.read() and page.grep(). For file pickers, page.click returns {fileChooserOpen:true}; finish with page.upload(null, [absolute paths]).
5. claude.ai: Plugins → the skill's detail page claude.ai/plugins/id/<name>%40My%20Uploads → 'More options for' → 'Upload new version'. ALWAYS update this way; never delete and re-upload, because that resets claude.ai's counter to v1 and breaks the metadata.version = vN match. Verify that the shown vN equals the bundle's metadata.version major.
6. ChatGPT: chatgpt.com/skills → Add skill → Upload (the chooser takes several files; batches of up to 12) → 'Replace existing'. Its list shows AI-rewritten summaries, so verify by name only.
7. Gemini: More options → Replace skill (or create a new one) with ONE zip per upload, since multi-file is refused. A new upload opens a draft that needs Create. Big skills save slowly; wait until 'Saving metadata…' finishes. Poll the snapshot for the 'Skill name' textbox; don't use waitForText('Skill instructions').
8. Grok: grok.com/skills → New Skill → Upload skill file (batches of up to 12) → Confirm overwrite. Reload before checking, because the edit view caches old content. REQUIRED AFTER ANY GROK UPLOAD OF spacecraft-markdown-document: click its row to open its page → 'More options' → 'Disable'. Grok's own gfm-markdown handles Markdown there. Confirm that its menu then offers 'Enable', and that gfm-markdown's menu still offers 'Disable'.
9. MiniMax: code.minimax.io (not agent.minimax.io) → Create → Upload a skill (single file) → wait for 'Saved to My skills' / 'Continue to add'. NEVER press 'Publish skill' or the menu's Publish: that is a public listing (Standard §6.4). To replace, use Delete from the menu, then upload.
10. Perplexity: perplexity.ai/plugins → Skills tab → Installed → 'Add custom' → 'Upload plugin or skill' (5 files per batch) → Submit. 'Similar skills found' is only a warning, so press Submit again. To replace or delete, open /plugins/skills/<uuid>, wait for the text 'Try asking' (not 'More actions', which is an aria label), then More actions → Replace or Delete → confirm.
11. Verify each platform before ticking. The Installed list on Perplexity shows at most 24 items, so check the rest one by one in the search box (wait about 3 s). Search-result link names read '<name> <description> by you'.
12. Tick only the verified items in the issue body: `gh issue view N --json body`, replace '- [ ] <skill>' under that platform's heading with '- [x]', then `gh issue edit N --body-file`. When everything is ticked, close the issue with a comment.
13. Only Construct skills are ever touched. Leave the user's other skills alone: the 11 personal ones on Gemini, the 8 originals on MiniMax, and ChatGPT's built-in skill-creator.

## Learned from past runs
- A run is capped at 60 s; do about 4–5 uploads or deletes per run and return progress so the next run resumes.
- Saved neo helpers share one namespace across hosts, so a helper on one host can run in place of a same-named one on another. Prefix helper names per site (pplx…, minimax…, grok…).
- page.readHelper output can't be re-saved as is. Save a function literal; helpers can take a third argument.
- Grok delete has no confirm dialog. Grok snapshots are heavy, so keep about 3 per run. Grok's Edit dialog has no on/off switch; Disable is only in the skill page's More options menu.
- Perplexity pages sometimes render blank; one page.reload() fixes it.
- The release manifest.json carries each skill's metadata.version, fingerprint and standard_version. `python3 .github/skill-release-manifest.py check . manifest.json` compares a checkout with a release.
- A full disk breaks both the shell and neo's own database (disk I/O error); free space before starting.
