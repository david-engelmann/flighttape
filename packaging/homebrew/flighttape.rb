class Flighttape < Formula
  desc "Canonical JSON flight tapes for finished AI agent runs"
  homepage "https://david-engelmann.github.io/flighttape/"
  version "1.0.0"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/flighttape/releases/download/v1.0.0/flighttape-aarch64-apple-darwin.tar.gz"
      sha256 "e6324554d7cee0efc4b0a5ab80edd4b1e536c85111b1e160fed578e12ac41bda"
    else
      url "https://github.com/david-engelmann/flighttape/releases/download/v1.0.0/flighttape-x86_64-apple-darwin.tar.gz"
      sha256 "821bf33a093d29592bfcb5f7891472768aa8dbbcf3db916c0c93bb3aa5e298c0"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/flighttape/releases/download/v1.0.0/flighttape-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "44e1956d760d2206cbd66990668de2e5f58dc9cc383aa4c6ee95aa7f68a39d69"
    else
      url "https://github.com/david-engelmann/flighttape/releases/download/v1.0.0/flighttape-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "101718d45ee14ec6059b6027266d257fa76e64aef1656dd34b6f8a8d90de3405"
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
