"use strict";

const fs = require("node:fs");
const path = require("node:path");

// Resolve browser binary for headless CI runs.
// Priority: env var > native Linux > WSL wrapper for Windows browser.
function findBrowser(envVar, nativeCandidates, winPath) {
	if (process.env[envVar]) return process.env[envVar];

	for (const bin of nativeCandidates) {
		try {
			if (fs.existsSync(bin)) return bin;
		} catch {
			/* skip */
		}
	}

	// WSL: Windows browser accessible via /mnt/c/
	if (winPath) {
		try {
			if (fs.existsSync(winPath)) return winPath;
		} catch {
			/* skip */
		}
	}

	return null;
}

const wslFirefoxWrapper = path.resolve(__dirname, "bin/firefox-wsl.sh");
const hasWslFirefox =
	fs.existsSync(wslFirefoxWrapper) &&
	fs.existsSync("/mnt/c/Program Files/Mozilla Firefox/firefox.exe");

const firefoxPath = findBrowser(
	"FIREFOX_BIN",
	["/usr/bin/firefox", "/usr/bin/firefox-esr", "/snap/bin/firefox"],
	hasWslFirefox ? wslFirefoxWrapper : null,
);

const chromePath = findBrowser("CHROME_BIN", [], null);

// Prefer native Linux Chrome if available, then native Firefox, then Firefox via WSL wrapper
const browser = chromePath ? "Chrome" : firefoxPath ? "Firefox" : "Chrome";
const browserPath = chromePath || firefoxPath;

const config = {
	test_page: "tests/index.html?hidepassed",
	disable_watching: true,
	launch_in_ci: [browser],
	launch_in_dev: [browser],
	browser_start_timeout: 120,
	browser_disconnect_timeout: 90,
	timeout: 120,
	browser_args: {
		Firefox: {
			ci: ["--headless", "--width=1440", "--height=900"],
			dev: ["--headless", "--width=1440", "--height=900"],
		},
		Chrome: {
			ci: [
				process.env.CI ? "--no-sandbox" : null,
				"--headless=new",
				"--no-sandbox",
				"--disable-gpu",
				"--disable-dev-shm-usage",
				"--disable-software-rasterizer",
				"--mute-audio",
				"--remote-debugging-port=0",
				"--window-size=1440,900",
			].filter(Boolean),
			dev: [
				"--headless=new",
				"--no-sandbox",
				"--disable-gpu",
				"--disable-dev-shm-usage",
				"--disable-software-rasterizer",
				"--mute-audio",
				"--remote-debugging-port=0",
				"--window-size=1440,900",
			],
		},
	},
};

if (browserPath) {
	config.browser_paths = { [browser]: browserPath };
}

module.exports = config;
