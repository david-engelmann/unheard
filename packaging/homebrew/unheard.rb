class Unheard < Formula
  desc "Scores standing agent instructions by observed obedience across recorded runs"
  homepage "https://david-engelmann.github.io/unheard/"
  version "0.2.0"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/unheard/releases/download/v0.2.0/unheard-v0.2.0-aarch64-apple-darwin.tar.gz"
      sha256 "aee5caba96232fdac7200521e6e381030c70b76bb24afa5c2cc3c9f731947ff3"
    else
      url "https://github.com/david-engelmann/unheard/releases/download/v0.2.0/unheard-v0.2.0-x86_64-apple-darwin.tar.gz"
      sha256 "9cbc1218d70360987f71292b262a2f3b73ea3ab5b185fd2f45e28f7dbcdfc1fb"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/unheard/releases/download/v0.2.0/unheard-v0.2.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "fd7f7d3296ce677b0a33187d4171884036a8b41e55e00183c00d7e6db15384e5"
    else
      url "https://github.com/david-engelmann/unheard/releases/download/v0.2.0/unheard-v0.2.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "dbb7b98b6c8aecb267605a8b277b1a6d90399b6da5694f505ffeebcc86503ad5"
    end
  end

  def install
    bin.install "unheard"
  end

  test do
    assert_match "unheard #{version}", shell_output("#{bin}/unheard --version")
  end
end
