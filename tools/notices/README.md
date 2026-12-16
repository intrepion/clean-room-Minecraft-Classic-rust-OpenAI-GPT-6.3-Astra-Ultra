# Additional desktop notices

Some macOS crates declare MIT in Cargo metadata and omit the license file in their archives. These copies are bundled only for their corresponding repositories. Missing notices for an unrecognized MIT source stop packaging.

- [Original objc2 license](https://github.com/madsmtm/objc2/blob/4fc083f1c6d6784577e38b0ee8dbd344481e2fd2/LICENSE.txt) from the revision listed by block2 0.5.1 and objc-sys 0.3.5. It supplies the MIT text with Steven Sheldon’s attribution. The same attribution and terms apply to [his dispatch crate](https://github.com/SSheldon/rust-dispatch/blob/82d6c7a5b75dc0c71c3f46f87bb6c16a476f7748/Cargo.toml).
- [Current objc2 MIT license](https://github.com/madsmtm/objc2/blob/7ae07cf7fd238026137ace8e62f94a43cab4870a/LICENSE-MIT.txt) supplies Mads Marquart’s attribution. Include both notices for MIT crates in that repository.

Review on dependency changes. Each installed package record lists the digests of the associated license texts in NOTICES.txt.
