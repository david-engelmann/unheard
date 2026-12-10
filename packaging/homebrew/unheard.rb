class Unheard < Formula
  desc "Scores standing agent instructions by observed obedience across recorded runs"
  homepage "https://david-engelmann.github.io/unheard/"
  version "0.2.1"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/unheard/releases/download/v0.2.1/unheard-v0.2.1-aarch64-apple-darwin.tar.gz"
      sha256 "93447f85516372b01366f328ee68f1f103257bb0c1b67d21e4ee768df659b690"
    else
      url "https://github.com/david-engelmann/unheard/releases/download/v0.2.1/unheard-v0.2.1-x86_64-apple-darwin.tar.gz"
      sha256 "deabc72f34b570f8d060931c56829305a3f0ef61775fb2c8fb7eba3d32f99f90"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/unheard/releases/download/v0.2.1/unheard-v0.2.1-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "8a9a9c9d0066e7b8b85fd39d45536d169ae157a7af836bea8f160df57edde023"
    else
      url "https://github.com/david-engelmann/unheard/releases/download/v0.2.1/unheard-v0.2.1-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "d5244f8bc743307fffb8f1478b5c33509f481db0d9793e5125887ec97dbd041e"
    end
  end

  def install
    bin.install "unheard"
  end

  test do
    assert_match "unheard #{version}", shell_output("#{bin}/unheard --version")
  end
end
