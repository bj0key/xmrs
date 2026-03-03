These are a collection of hobby projects for parsing & playing module files.

## `xmparse`
A library for loading XM module files, as defined by FastTracker 2's standard, plus a handful of common format modifications. Loads all files I've tested so far just fine, though there may be some variations that refuse to load, or load incorrectly.

## `xmplayer`
An executable for playback of said XM files.  
As of right now, this is still *super* WIP, and so only exists as a CLI tool that, when passed a filename, will read the files and play the embedded samples (`xmparse filename.xm`).