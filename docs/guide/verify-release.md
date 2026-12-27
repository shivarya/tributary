# Verify a Tributary installer before running it

Keep antivirus protection enabled. If a security product quarantines the
file, leave it there. Report the detection name, version and SHA-256 if
available. Never post credentials or browser data.

Use a trusted checkout of Tributary,
Python 3.9+ and a recent [GitHub CLI](https://cli.github.com/) with
`gh attestation verify` and `--source-ref` support. Install the CLI outside
the checkout and Downloads folder. Authenticate with GitHub CLI beforehand.
Verification requires network access. The CLI queries GitHub using the file
digest. The script does not launch the installer.

From the repository root in PowerShell, for the Windows x64 v1.5.0 installer:

```powershell
py -3 -I scripts/verify_release.py "$HOME/Downloads/Tributary_1.5.0_x64-setup.exe" v1.5.0
```

For another release, change the file path and tag. `--commit` and `--sha256` also check
the full commit ID and the installer digest. A checksum from the same download page alone cannot
prove origin.

Exit code zero means GitHub CLI verified an attestation for the file,
official repository, release workflow and requested tag. A nonzero exit
means verification did not complete successfully. Stop and investigate
before installing. A valid attestation cannot rule out malicious code,
compromised build dependencies or a compromised publisher. It does not
replace Windows Authenticode or an antivirus scan.

Run the offline tests with `python -m unittest discover -s scripts -p test_verify_release.py`.
They simulate GitHub CLI responses. See [SECURITY.md](../../SECURITY.md)
for the direct GitHub CLI procedure.
