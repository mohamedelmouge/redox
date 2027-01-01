# The orbital source the image is built from

`scheme.rs` and `window.rs` here are the whole files, not diffs. The five
patches in `../patches/` are the readable record of each feature (minimise,
window list, rounded corners, close hover, F1 grab); these two files are what
the build actually compiles, because the review round that followed those
patches changed the same regions again and a stack of patches stopped being
the clearest way to say what the server does.

`orbital.yml` applies the patches first, then copies these two files over the
result, so the tree it builds is exactly this one.
