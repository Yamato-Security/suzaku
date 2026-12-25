<div align="center">
 <p>
    <img alt="Suzaku Logo" src="logo.jpeg" width="60%">
 </p>

 <p>
   <b>Suzaku (朱雀) is a Sigma-based threat hunting and fast forensics timeline generator for cloud logs.</b><br/>
   Created by <a href="https://github.com/Yamato-Security">Yamato Security</a> and written in
   <a href="https://www.rust-lang.org/">Rust</a> — imagine
   <a href="https://github.com/Yamato-Security/hayabusa">Hayabusa</a>, but for cloud logs.
 </p>

 <p>
    <a href="https://github.com/Yamato-Security/suzaku/releases"><img src="https://img.shields.io/github/v/release/Yamato-Security/suzaku?color=blue&label=Stable%20Version&style=flat"/></a>
    <a href="https://github.com/Yamato-Security/suzaku/releases"><img src="https://img.shields.io/github/downloads/Yamato-Security/suzaku/total?style=flat&label=GitHub%F0%9F%A6%85Downloads&color=blue"/></a>
    <a href="https://github.com/Yamato-Security/suzaku/stargazers"><img src="https://img.shields.io/github/stars/Yamato-Security/suzaku?style=flat&label=GitHub%F0%9F%A6%85Stars"/></a>
    <a href="https://github.com/Yamato-Security/suzaku/blob/main/LICENSE.txt"><img alt="License: RPL-1.5" src="https://img.shields.io/badge/License-RPL--1.5-blue.svg?style=flat"/></a>
    <a href="https://www.blackhat.com/us-25/arsenal/schedule/index.html#cloud-log-fast-forensics-with-yamato-securitys-suzaku-45630"><img src="https://img.shields.io/badge/Black%20Hat%20Arsenal%20USA-2025-blue"></a>
    <a href="https://twitter.com/SecurityYamato"><img src="https://img.shields.io/twitter/follow/SecurityYamato?style=social"/></a>
 </p>

 <h2>
   📖 <a href="https://yamato-security.github.io/suzaku/">Read the Documentation&nbsp;→</a>
 </h2>

 <sub>
   Available in 15 languages — English · 日本語 · 繁體中文 · 한국어 · Deutsch · Türkçe · Français ·
   Español · Português (Brasil) · Українська · हिन्दी · Bahasa Indonesia · မြန်မာဘာသာ · ไทย · العربية
 </sub>
</div>

---

## 🦅 About

Suzaku (朱雀) — the "Vermilion Bird" that rules the southern heavens above the clouds — is a
**threat hunting and fast forensics timeline generator for cloud logs**, written in memory-safe
[Rust](https://www.rust-lang.org/). Think of [Hayabusa](https://github.com/Yamato-Security/hayabusa)
but for cloud logs instead of Windows event logs, with native
[Sigma](https://github.com/SigmaHQ/sigma) detection for AWS CloudTrail, Azure/Entra ID/M365, and
Google Workspace.

Among thousands of cloud API calls, Suzaku finds the attacks in the noise and gives you a DFIR
timeline with only the events you need — plus summaries of attacker activity (source IPs,
geo-location, regions, user agents) to pivot on.

## 🆕 v3.2.1 — Christmas Release

Suzaku now uses sigma-rust v0.7.5, whose faster literal matching leaves detection results
unchanged. See the [changelog](https://yamato-security.github.io/suzaku/resources/changelog/)
for details.

## v3.2.0 — Christmas Release

Scripts can now rely on exit code `1` when Suzaku rejects an input file, a time range or
a rule configuration. Invalid search filters and regular expressions also leave existing
results intact, even with `--clobber`. See the
[changelog](https://yamato-security.github.io/suzaku/resources/changelog/) for details.

## v3.1.1 — Winter Release

Correlation rules now use sliding time windows. For example, three failed console logins from
the same IP at `12:04:58`, `12:04:59` and `12:05:00` now trigger “Many Failed Logins” even
though the clock crossed a five-minute boundary.

## v3.1.0 — Winter Release

- **Correlation rules fixed:** correlations now count per source IP, access key or user, as their
  `group-by` fields say, instead of across every user in the log. Ordered correlations such as
  "S3 Enum After GetCallerIdentity" also fire when a step repeats. Correlation results can differ
  from v3.0.0. See the
  [changelog](https://yamato-security.github.io/suzaku/resources/changelog/) for details.
- **New license:** Suzaku is now licensed under the
  [Reciprocal Public License 1.5 (RPL-1.5)](LICENSE.txt) instead of the GNU AGPLv3.

## v3.0.0 — Vulnpocalypse Release

- **Google Workspace support:** The new `gws-timeline` command analyzes Google Workspace Reports
  API logs. Thank you to [Eric Capuano (@ecapuano)](https://github.com/ecapuano) for this major
  contribution in [#194](https://github.com/Yamato-Security/suzaku/pull/194).
- **AWS Management Console CSV support:** AWS CloudTrail Event history CSV downloads can now be
  analyzed directly by the AWS commands. Thank you to
  [Fukusuke Takahashi (@fukusuket)](https://github.com/fukusuket) for the implementation in
  [#204](https://github.com/Yamato-Security/suzaku/pull/204).

AWS Console CSV is a convenient but **lossy summary format**. It omits many nested fields used by
Sigma rules, including detailed identity, request, response, and error data; approximately 22 of
796 current rules therefore cannot match it. Downloads contain one region at a time, so collect
every relevant region (including `us-east-1` for global events). Suzaku currently recognizes the
English Console CSV headers only. Prefer CloudTrail JSON for complete investigations. See the
[Console CSV guide](https://yamato-security.github.io/suzaku/getting-started/console-csv-input/)
for the full field mapping and limitations.

## 📖 Documentation

All documentation now lives on a dedicated, searchable, multi-language site:

> ### 👉 **[yamato-security.github.io/suzaku](https://yamato-security.github.io/suzaku/)**

| Section | |
| --- | --- |
| 🚀 [Getting Started](https://yamato-security.github.io/suzaku/getting-started/) | Download, install and run Suzaku |
| ⌨️ [Command Reference](https://yamato-security.github.io/suzaku/commands/) | Analysis, DFIR Summary and DFIR Timeline commands |
| 🧩 [Native Sigma Support](https://yamato-security.github.io/suzaku/rules/) | Sigma detection and correlation rules |
| 📦 [Resources](https://yamato-security.github.io/suzaku/resources/companion-projects/) | Companion projects, changelog, contributing |

## ⬇️ Download

Grab the latest binaries from the [**Releases page**](https://github.com/Yamato-Security/suzaku/releases),
or see [Getting Started](https://yamato-security.github.io/suzaku/getting-started/) for building from source.

## 🗂️ Looking for the old README?

The previous single-page README is preserved unchanged:

- 📄 [**OLD-README.md**](OLD-README.md) — English
- 📄 [**OLD-README-Japanese.md**](OLD-README-Japanese.md) — 日本語

## 🤝 Contributing & License

Contributions and bug reports are welcome — see
[Contributing & Support](https://yamato-security.github.io/suzaku/resources/contributing/).
[Read the contributor guide and sign the organization CLA](CONTRIBUTING.md#how-to-sign).
Suzaku is licensed under the [Reciprocal Public License 1.5 (RPL-1.5)](LICENSE.txt). Detection rules are
licensed under the [Detection Rule License (DRL) 1.1](https://github.com/Yamato-Security/suzaku-rules/blob/main/LICENSE).

---

<div align="center">
  Made with 🦅 by <a href="https://github.com/Yamato-Security">Yamato Security</a>
  &nbsp;·&nbsp; <a href="https://twitter.com/SecurityYamato">@SecurityYamato</a>
</div>
