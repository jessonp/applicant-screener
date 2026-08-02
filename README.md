# Applicant Screener

A desktop app for bulk-screening job applicant resumes against your own hiring criteria. Point it at a folder (or a handful of files) of PDF resumes, and it sorts candidates into **Qualified**, **Rejected**, and **Needs Review** — either with a free instant keyword scan, or a Claude-AI-powered scan that actually reads and judges each resume against your criteria.

Works for any role, not just IT — the title, criteria, and required skills are entirely up to you.

## How it works

1. **Create a hiring round** — give it a title, describe the role in your own words, list required skills, and set a minimum years of experience.
2. **Scan resumes** — pick individual PDF files or a whole folder. Choose between:
   - **Quick Scan** — free, instant, works offline. Matches required skill keywords in the resume text and does a best-effort scan for years of experience.
   - **AI Scan** — sends each resume's text and your criteria to Claude (Anthropic), which extracts the candidate's name and experience and returns a real qualification verdict with a written rationale. Requires your own Anthropic API key (see **Settings**) and costs roughly $0.01 per resume.
3. **Review candidates** — qualified, rejected, and needs-review candidates are listed in paginated tables, each with matched/missing skills and a one-click **Open** to view the original PDF.
4. Resumes are always **copied**, never moved or deleted — your original files are left exactly where they were. The app keeps its own organized copies per hiring round, and you can delete a hiring round or an individual candidate (with a confirmation prompt) to clean those up later.

All data — hiring rounds, candidates, your API key — is stored locally in a SQLite database on your machine. Nothing leaves your computer except the resume text sent to Anthropic's API, and only when you explicitly choose AI Scan.

## Installing

### Download a build

Prebuilt installers for macOS, Windows, and Linux are published on the [Releases page](../../releases).

> **These builds are unsigned** (no Apple Developer / Windows code-signing certificate yet), so your OS will warn you before the first launch. This is expected — here's how to get past it:

**macOS** — you'll see *"Applicant Screener" is damaged and can't be opened*. This isn't a real problem with the app; it's Gatekeeper reacting to the missing signature plus the quarantine flag your browser adds to downloads. Fix it by running this in Terminal (adjust the path if you installed it somewhere other than `/Applications`):

```bash
xattr -cr "/Applications/Applicant Screener.app"
```

Then open the app normally. You only need to do this once per install.

**Windows** — you'll see a *"Windows protected your PC"* SmartScreen warning. Click **More info**, then **Run anyway**.

### Build from source

Requirements: [Node.js](https://nodejs.org) 18+, [Rust](https://www.rust-lang.org/tools/install), and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your OS.

```bash
git clone <this-repo-url>
cd applicant-screener
npm install
npm run tauri dev     # run in development
npm run tauri build   # produce an installer for your platform
```

## Using the app

1. Open **Settings** and paste in your Anthropic API key if you want to use AI Scan (get one at [console.anthropic.com](https://console.anthropic.com)). Quick Scan works without one.
2. On the **Hiring Rounds** page, click **+ New Hiring Round** and fill in the role details.
3. Click **Scan Resumes**, choose Quick Scan or AI Scan, select resume file(s) or a folder, and run the scan.
4. Click **View Candidates** to browse results across the Qualified / Rejected / Needs Review tabs. Click **Open** to view a resume, or **Delete** to remove a candidate.
5. Edit or delete a hiring round at any time from the main list.

## Tech stack

- [Tauri v2](https://tauri.app) (Rust) — desktop shell, native file dialogs, local SQLite storage
- [Vue 3](https://vuejs.org) + TypeScript — frontend
- [Claude](https://www.anthropic.com) (Anthropic API) — AI Scan mode

## Support

Do you like my work? You can [buy me a coffee ☕](https://ko-fi.com/jessonpaloma).
