//! Telling a Microsoft Store copy apart from one ship-shape may update.

// Elsewhere these have nothing to do, so clippy would make them const on those platforms only.
#![cfg_attr(not(target_os = "windows"), allow(clippy::missing_const_for_fn))]

/// Whether this process runs from an MSIX package, which is how the Microsoft Store installs apps.
///
/// Such a copy cannot replace its own files: its folder is read-only and the Store delivers its
/// updates. Its Run key and file association writes are private to the package, so Windows never
/// sees those either. Always false on other platforms.
#[must_use]
pub fn store_install() -> bool {
	#[cfg(target_os = "windows")]
	{
		#[link(name = "kernel32")]
		unsafe extern "system" {
			fn GetCurrentPackageFullName(length: *mut u32, name: *mut u16) -> i32;
		}
		const ERROR_INSUFFICIENT_BUFFER: i32 = 122;
		let mut length = 0;
		// SAFETY: a zero length with a null buffer only asks for the size.
		let result = unsafe { GetCurrentPackageFullName(&raw mut length, std::ptr::null_mut()) };
		result == ERROR_INSUFFICIENT_BUFFER
	}
	#[cfg(not(target_os = "windows"))]
	{
		false
	}
}

/// Creates `dir`, an app's folder under `AppData`, so that other programs can see it too.
///
/// Windows keeps a folder that a Store copy creates under `AppData` private to the package. The
/// programs the app downloads and runs, and scheduled tasks, then find nothing there. A folder
/// that something outside the package created stays shared, and so does everything the app puts in
/// it, so a Store copy has `cmd` create it. Call this before anything else writes to `dir`. It
/// does nothing for a copy that is not from the Store, or when `dir` exists.
pub fn share_data_folder(dir: &std::path::Path) {
	#[cfg(target_os = "windows")]
	if store_install() && !dir.exists() {
		use std::os::windows::process::CommandExt;
		const CREATE_NO_WINDOW: u32 = 0x0800_0000;
		// Best effort: without it the app still works, only privately.
		let _ = std::process::Command::new("cmd")
			.raw_arg(format!("/d /c mkdir \"{}\"", dir.display()))
			.creation_flags(CREATE_NO_WINDOW)
			.status();
	}
	#[cfg(not(target_os = "windows"))]
	let _ = dir;
}

#[cfg(test)]
mod tests {
	#[test]
	fn an_unpackaged_build_is_not_a_store_install() {
		assert!(!super::store_install());
	}
}
