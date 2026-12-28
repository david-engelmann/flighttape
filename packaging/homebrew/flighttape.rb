class Flighttape < Formula
  desc "Canonical JSON flight tapes for finished AI agent runs"
  homepage "https://david-engelmann.github.io/flighttape/"
  version "1.1.0"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/flighttape/releases/download/v1.1.0/flighttape-aarch64-apple-darwin.tar.gz"
      sha256 "0feaaee8c94e6fe9bb1c7ae71fa0a912b53020d796daa35092f1ca8913dfea9a"
    else
      url "https://github.com/david-engelmann/flighttape/releases/download/v1.1.0/flighttape-x86_64-apple-darwin.tar.gz"
      sha256 "605a51f6f054a36ec5f59efe634f1e125399e0ac28255139c5b7729b1a772ff2"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/flighttape/releases/download/v1.1.0/flighttape-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "0314c5d869d48112e8448a840ebf2fa9b54eb0436015f8b9f1d69358ed06ec2f"
    else
      url "https://github.com/david-engelmann/flighttape/releases/download/v1.1.0/flighttape-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "5445c057a9167a9ad7b9abd75cee33d98ce6fc5536846b03d3f1caeb4b5f7e91"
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
