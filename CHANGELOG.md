# Changelog

## v0.2.0 (2027-01-01)

### Breaking changes

- `CupxWriter` borrows its data instead of taking ownership. `CupxWriter::new()` takes a `&CupFile`, `add_picture()` takes the filename as a `&str`, and `PictureSource` contains a `&[u8]` or `&Path`. Pass `&cup_file`, `&bytes[..]` or `path.as_path()` instead of owned values. ([`4bf0fe7`](https://github.com/glide-rs/seeyou-cupx/commit/4bf0fe78aa04b0ba1eeed85155a2afe8800bd68d))
- `Warning` is marked as `#[non_exhaustive]` and has a new `InvalidPicturesArchive` variant, so matches on it need a wildcard arm. ([#23](https://github.com/glide-rs/seeyou-cupx/pull/23))
- The `seeyou-cup` crate, which is re-exported as `seeyou_cupx::cup`, is updated from v0.3 to v0.4. `Waypoint::elevation` is now an `Option<Elevation>`, and `RunwayDimension` has a new `Feet` variant. See the [`seeyou-cup` changelog](https://github.com/glide-rs/seeyou-cup/blob/main/CHANGELOG.md) for all changes. ([#17](https://github.com/glide-rs/seeyou-cupx/pull/17))
- The `zip` crate is updated from v5 to v9 and requires Rust 1.89 or newer. Code that uses the `ZipError` in `Error::Zip` must use the same `zip` version. ([#20](https://github.com/glide-rs/seeyou-cupx/pull/20))

### Fixes

- A damaged pictures archive no longer makes reading the whole file fail in most cases. The waypoints and tasks are returned without pictures, together with an `InvalidPicturesArchive` warning. ([#23](https://github.com/glide-rs/seeyou-cupx/pull/23))
- Pictures are no longer missing when the end record of the pictures archive crosses a 64 KiB boundary, counted from the end of the file. ([#22](https://github.com/glide-rs/seeyou-cupx/pull/22))
- The `POINTS.CUP` entry is found in any case, such as `points.cup`. Files with other spellings were rejected before. ([#8](https://github.com/glide-rs/seeyou-cupx/pull/8))
- Picture names in UTF-8 are decoded correctly when the ZIP entry is not marked as UTF-8, such as `Mü.jpg` instead of `M├╝.jpg`. ([#20](https://github.com/glide-rs/seeyou-cupx/pull/20))

## v0.1.0 (2025-10-06)

### Breaking changes

- `Error` has a new `InvalidFilename` variant, so exhaustive matches must handle it. ([`d5dd91f`](https://github.com/glide-rs/seeyou-cupx/commit/d5dd91f1d5eac657ff18f14efb852e208422b7e9))
- The `seeyou-cup` crate is updated from v0.2 to v0.3, which renames `CupEncoding` to `Encoding`. ([`107b1da`](https://github.com/glide-rs/seeyou-cupx/commit/107b1daeaa93fa52660294729cef80952661b12e))

### Features

- `CupxWriter` writes CUPX files with waypoints, tasks and pictures. ([`d5dd91f`](https://github.com/glide-rs/seeyou-cupx/commit/d5dd91f1d5eac657ff18f14efb852e208422b7e9))
- The `seeyou-cup` crate is re-exported as `seeyou_cupx::cup`, so it is no longer needed as a separate dependency. ([`612ee38`](https://github.com/glide-rs/seeyou-cupx/commit/612ee38176bad59282ef11ac03040108776d22e3))

### Fixes

- Pictures are no longer missing in files where the end record of the pictures archive is more than 64 KiB away from the end of the file. ([`7bade88`](https://github.com/glide-rs/seeyou-cupx/commit/7bade88c468bc0a13044eee46b37d07c41c0c4ff))

### Documentation

- The crate has API documentation with examples. ([`7750dc8`](https://github.com/glide-rs/seeyou-cupx/commit/7750dc872e10d48e2fc244f903d6957b37b25f23))

## v0.0.1 (2025-10-05)

- First usable release with support for reading waypoints, tasks and pictures from SeeYou CUPX files.

## v0.0.0 (2025-10-05)

- Placeholder release without functionality.
