class Flighttape < Formula
  desc "Canonical JSON flight tapes for finished AI agent runs"
  homepage "https://david-engelmann.github.io/flighttape/"
  version "1.0.0"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/flighttape/releases/download/v1.0.0/flighttape-aarch64-apple-darwin.tar.gz"
      sha256 "PENDING_RELEASE_SHA256_AARCH64_APPLE_DARWIN"
    else
      url "https://github.com/david-engelmann/flighttape/releases/download/v1.0.0/flighttape-x86_64-apple-darwin.tar.gz"
      sha256 "PENDING_RELEASE_SHA256_X86_64_APPLE_DARWIN"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/flighttape/releases/download/v1.0.0/flighttape-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "PENDING_RELEASE_SHA256_AARCH64_UNKNOWN_LINUX_GNU"
    else
      url "https://github.com/david-engelmann/flighttape/releases/download/v1.0.0/flighttape-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "PENDING_RELEASE_SHA256_X86_64_UNKNOWN_LINUX_GNU"
    end
  end

  def install
    bin.install "flighttape"
    man1.install "man/flighttape.1"
    bash_completion.install "completions/flighttape.bash" => "flighttape"
    zsh_completion.install "completions/_flighttape"
    fish_completion.install "completions/flighttape.fish"
  end

  test do
    assert_match "flighttape #{version}", shell_output("#{bin}/flighttape --version")
  end
end
