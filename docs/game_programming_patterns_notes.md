# Link
https://gameprogrammingpatterns.com/contents.html


# Why write this book

Most game programming books I’ve seen fall into one of two categories:

* Domain-specific books. These narrowly-focused books give you a deep dive on some specific aspect of game development.

* Whole-engine books. In contrast, these try to span all of the different parts of an entire game engine.

The problem: 

Books specific to a domain rarely tell you how that chunk of code interacts with the rest of the game. You may be a wizard at physics and rendering, but do you know how to tie them together gracefully?

The second category covers that, but I often find whole-engine books to be too monolithic and too genre-specific.

# Command advantages
* loose coupling: separating the code that requests an action from the code that performs it
* Configurable input mapping: Allows players to remap controls without modifying the underlying input-handling logic
* Undo and redo (combining differential undo + state storage)
* Replay functionality
* Multiplayer networking

# Flyweight advantages
* Memory efficiency: Shared resources (like textures or models) are reused across multiple instances, reducing memory usage

# Observer advantages
* 
