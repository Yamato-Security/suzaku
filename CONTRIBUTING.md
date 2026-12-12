# Contributing to Suzaku

Before we merge code, documentation, tests, or other contributed material, we ask the rights holder to sign the [Yamato Security Contributor License Agreement v2.0](https://github.com/Yamato-Security/yamato-security.github.io/blob/468e7435ba6446d211feaacb2885efc12c8b69ae/CLA.md). Bug reports that only describe a problem can be submitted without a signature.

## How to sign

[Sign with your GitHub account](https://cla-assistant.io/Yamato-Security/suzaku). One acceptance covers the rights holder’s eligible past and future contributions across Yamato-Security projects. You can sign before opening a pull request. If you already signed this organization agreement in the same capacity for another project, that signature applies here too.

You retain ownership. The agreement allows Zachary Mathis and Shirofune Security Co., Ltd. to use contributions in paid, proprietary products and commits them to keeping accepted contributions freely available as open-source code. If your employer or client owns the work, obtain authorization. For private acceptance or earlier repository-specific signatures, see the [organization signing instructions](https://github.com/Yamato-Security/yamato-security.github.io/blob/main/CLA-SIGNING.md).

## Pull request checks

CLA Assistant reports the signing status as `license/cla`. The separate `cla/required` check verifies the PR opener, commit authors and human co-authors against the [organization’s verified signer registry](https://github.com/Yamato-Security/yamato-security.github.io/blob/main/cla-signatures.json). A maintainer verifies and registers a new acceptance once. After registration, comment `/cla recheck` on an open PR to refresh that check.

Repository admins can require the `cla/required` status from **GitHub Actions** in branch protection or a ruleset for `main`. Preserve any other required checks. The workflow publishes the status on the PR head commit.
