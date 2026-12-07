# Code signing setup

The Release workflow (`.github/workflows/release.yml`) signs each platform by
itself as soon as that platform's GitHub secrets exist. Until then it builds
unsigned, exactly as before. Nothing in the code needs to change: do the steps
below, add the secrets, and run a release.

Add secrets at **GitHub > rathboma/escribo-app > Settings > Secrets and
variables > Actions > New repository secret**.

You can do the three platforms in any order, and independently.

---

## 1. Windows (exe installer, portable exe, msi)

The workflow uses **Azure Artifact Signing** (Microsoft's service, formerly
"Trusted Signing"). It costs $9.99/month and there is no hardware token.

**Check eligibility first.** It is open to organizations in the USA, Canada,
the EU and the UK, and to individuals in the USA and Canada. The certificate
shows your validated legal name (the company name exactly as registered). If
you aren't eligible, see "Alternative" at the end of this section.

1. **Azure subscription.** Sign in at <https://portal.azure.com>. Create a pay-as-you-go
   subscription if you have none.
2. **Register the provider.** Subscriptions > your subscription > Resource
   providers > search `Microsoft.CodeSigning` > Register.
3. **Create the signing account.** Search the portal for "Artifact Signing
   Accounts" > Create. Pick a resource group (new: `escribo-signing`), a name
   (for example `escribo`), a region (for example East US), and the **Basic**
   tier. Note the **Account URI** on its overview page, for example
   `https://eus.codesigning.azure.net/`. That is `AZURE_SIGNING_ENDPOINT`.
4. **Give yourself the verifier role.** On the account: Access control (IAM) >
   Add role assignment > **Artifact Signing Identity Verifier** > your own user.
5. **Verify your identity.** On the account: Identity validations > New >
   **Public** > Organization (or Individual). Enter the legal name, address,
   website (escriboapp.com) and a work email on that domain. Microsoft checks
   it, which usually takes 1 to 7 business days; you'll get emails asking for
   documents if needed. Wait until the status is **Completed**.
6. **Create a certificate profile.** On the account: Certificate profiles >
   Create > **Public Trust** > pick the validation from step 5. Name it, for
   example `escribo-public`. That name is `AZURE_SIGNING_PROFILE`.
7. **Create the CI identity.** Portal > Microsoft Entra ID > App registrations
   > New registration, name `escribo-github-signing`, defaults otherwise.
   On its overview page copy the **Application (client) ID** and the
   **Directory (tenant) ID**. Then Certificates & secrets > New client secret
   (24 months) and copy the secret's **Value** right away (it is shown once).
   Put a reminder in your calendar to renew it before it expires.
8. **Let the CI identity sign.** Back on the signing account: Access control
   (IAM) > Add role assignment > **Artifact Signing Certificate Profile
   Signer** > Members: select `escribo-github-signing`.
9. **Add these six GitHub secrets:**

   | Secret | Value |
   | --- | --- |
   | `AZURE_TENANT_ID` | Directory (tenant) ID from step 7 |
   | `AZURE_CLIENT_ID` | Application (client) ID from step 7 |
   | `AZURE_CLIENT_SECRET` | the client secret Value from step 7 |
   | `AZURE_SIGNING_ENDPOINT` | Account URI from step 3, e.g. `https://eus.codesigning.azure.net/` |
   | `AZURE_SIGNING_ACCOUNT` | account name from step 3, e.g. `escribo` |
   | `AZURE_SIGNING_PROFILE` | profile name from step 6, e.g. `escribo-public` |

10. **Check it.** Run a prerelease (Actions > Release > Run workflow, tag like
    `v1.0.2-beta.1`). The Windows job's "Check the signatures" step lists every
    file as `Valid`. On a Windows machine, right-click the downloaded installer
    > Properties > Digital Signatures shows your name.

What to expect: the installer, portable exe, msi and the app inside them are
signed and timestamped. SmartScreen may still show "Windows protected your PC"
for the first downloads of a new signed app until it builds reputation; it
goes away with downloads over days to weeks, and it now names you as the
publisher instead of "Unknown publisher". The Inno Setup uninstaller is not
signed separately (it only matters when someone uninstalls).

**Alternative if you're not eligible:** buy an OV code signing certificate
from a CA that offers cloud signing for CI (SSL.com eSigner, or Certum
SimplySign; about $130 to $300/year). Since 2023, CAs no longer hand out
certificate files: the key lives in their cloud HSM, so the workflow's signing
steps would have to call that CA's tool instead. Ask Claude to switch the
workflow once you have the account.

---

## 2. macOS (dmg)

The workflow signs with a **Developer ID Application** certificate, then
**notarizes** and staples the dmg, so it opens with no Gatekeeper warning.

1. **Join the Apple Developer Program** at <https://developer.apple.com/programs/enroll/>
   ($99/year). Enroll as an **organization** if you want the company name
   shown (needs a D-U-N-S number, which Apple helps you get free; takes a few
   days), or as an individual to show your own name. Only the **Account
   Holder** can create a Developer ID certificate.
2. **Create the certificate** on a Mac: Xcode > Settings > Accounts > select
   your team > Manage Certificates > **+** > **Developer ID Application**.
   (Without Xcode: Keychain Access > Certificate Assistant > Request a
   Certificate from a Certificate Authority, save to disk, then upload it at
   developer.apple.com > Certificates > + > Developer ID Application, choose
   the G2 Sub-CA, download the .cer and double-click it.)
3. **Export it as .p12.** Keychain Access > login keychain > My Certificates >
   right-click "Developer ID Application: …" (expand it: the private key must
   be underneath) > Export > .p12 > set a strong password.
4. **Encode it:** `base64 -i DeveloperID.p12 | pbcopy`
5. **Create a notarization API key.** <https://appstoreconnect.apple.com> >
   Users and Access > Integrations > App Store Connect API > Team Keys >
   **+**, name `escribo-notary`, access **Developer**. Download the
   `AuthKey_XXXXXXXXXX.p8` file (only downloadable once). Note the **Key ID**
   in the table and the **Issuer ID** above it.
6. **Add these five GitHub secrets:**

   | Secret | Value |
   | --- | --- |
   | `MACOS_CERTIFICATE` | the base64 text from step 4 |
   | `MACOS_CERTIFICATE_PASSWORD` | the .p12 password from step 3 |
   | `APPLE_API_KEY` | the whole text of the .p8 file (open it in a text editor) |
   | `APPLE_API_KEY_ID` | Key ID from step 5 |
   | `APPLE_API_ISSUER` | Issuer ID from step 5 |

7. **Check it.** Run a prerelease. The macOS job logs "Signing as: Developer
   ID Application: …", then the notary result `status: Accepted`, and
   `spctl` reports `accepted, source=Notarized Developer ID`. A downloaded dmg
   then opens without right-click > Open.

Keep the .p12 and .p8 in your password manager and delete loose copies. The
certificate is valid for 5 years; signed releases keep working after it
expires because they're timestamped.

---

## 3. Linux: GPG for deb/rpm and the apt/dnf repos

One GPG key does three jobs: it signs the .rpm files, signs `SHA256SUMS` on
each release, and signs the apt and dnf repositories that
`release-published.yml` publishes to repo.escriboapp.com.

The repo already carries a public key, `build/escribo.key`
(fingerprint `0B58 BEC6 6860 50C5 1E35 7B13 4CB4 D058 DB2B 3D4D`,
`escribo <hello@escriboapp.com>`, created 2026-09-16, no expiry), and the
deb/rpm install scripts embed it.

1. **Find the private key.** Run `gpg --list-secret-keys 0B58BEC6686050C51E357B134CB4D058DB2B3D4D`
   on the machine where it was made. If it's there, skip to step 3.
2. **If you can't find it, make a new one** and replace the public key:
   ```sh
   gpg --batch --passphrase '' --quick-gen-key "escribo <hello@escriboapp.com>" rsa4096 sign never
   gpg --list-secret-keys hello@escriboapp.com     # note the 40-character fingerprint
   gpg --armor --export <FINGERPRINT> > escribo.key
   ```
   Then ask Claude to put the new `escribo.key` into `build/escribo.key` and
   both postinstall scripts (it's a three-file change). No passphrase is
   simplest for CI; the key then lives only in GitHub secrets and your
   offline backup. If you prefer a passphrase, also set `GPG_PASSPHRASE`.
3. **Export the private key and back it up** (password manager, or an
   encrypted USB stick):
   ```sh
   gpg --armor --export-secret-keys <FINGERPRINT> > escribo-private.asc
   ```
4. **Add the GitHub secret** `GPG_PRIVATE_KEY` = the whole text of
   `escribo-private.asc` (plus `GPG_PASSPHRASE` if it has one). Then shred
   the loose file: `shred -u escribo-private.asc`.
   From the next release on, the .rpm files are signed and the release gains
   `SHA256SUMS.asc`.
5. **Publish the public key** so people can verify downloads:
   `gpg --keyserver hkps://keys.openpgp.org --send-keys <FINGERPRINT>` (then
   confirm the email it sends). `publish_rpm.sh` also uploads it to
   `https://repo.escriboapp.com/escribo.key` on each repo publish.

### Turning on the apt/dnf repos (automatic updates for deb/rpm users)

Released debs/rpms don't register the repo yet, because a repo source that
doesn't exist makes `apt update` fail for the whole machine. To turn it on:

6. **Cloudflare R2.** Create a bucket, attach custom domains
   `repo.escriboapp.com` and `download.escriboapp.com` to it (bucket >
   Settings > Custom Domains), and create an R2 API token with Object Read &
   Write on that bucket.
7. **Add four GitHub secrets:** `ACCESS_KEY_ID`, `SECRET_ACCESS_KEY` (from the
   token), `ENDPOINT_URL` (`https://<account-id>.r2.cloudflarestorage.com`)
   and `BUCKET_NAME`.
8. **Publish once:** Actions > Release - Publish Downloads > Run workflow >
   tag of the latest release (one that has debs/rpms). Check that
   `https://repo.escriboapp.com/deb/dists/stable/Release` and
   `https://repo.escriboapp.com/rpm/repodata/repomd.xml` load.
9. **Flip the switch:** Settings > Secrets and variables > Actions >
   **Variables** > New repository variable `LINUX_REPO` = `true`. Releases
   from then on ship debs/rpms that add the repo when installed. After each
   release, run step 8 again for the new tag (it can't start by itself:
   GitHub doesn't chain workflows started by its own token).

People who installed a deb/rpm from before step 9 have no repo; they get it
by installing a newer package once.

---

## Quick reference: every secret

| Platform | Secrets | Turns on |
| --- | --- | --- |
| Windows | `AZURE_TENANT_ID`, `AZURE_CLIENT_ID`, `AZURE_CLIENT_SECRET`, `AZURE_SIGNING_ENDPOINT`, `AZURE_SIGNING_ACCOUNT`, `AZURE_SIGNING_PROFILE` | signed exe, installer, msi |
| macOS | `MACOS_CERTIFICATE`, `MACOS_CERTIFICATE_PASSWORD` | Developer ID signature |
| macOS | `APPLE_API_KEY`, `APPLE_API_KEY_ID`, `APPLE_API_ISSUER` | notarization (needs the two above) |
| Linux | `GPG_PRIVATE_KEY` (+ `GPG_PASSPHRASE`) | signed rpm, `SHA256SUMS.asc`, repo publishing |
| Linux repos | `ACCESS_KEY_ID`, `SECRET_ACCESS_KEY`, `ENDPOINT_URL`, `BUCKET_NAME`, variable `LINUX_REPO=true` | apt/dnf repos and auto-updates |
