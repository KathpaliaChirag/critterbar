// CLAUDE 28-12-26 :: the library half is everything that does NOT talk to Windows:
// drawing, font, art, the pet's behaviour, the layout. Keeping it apart means it
// can be tested without opening a window. main.rs + win.rs are the Windows half.
pub mod art;
pub mod canvas;
pub mod designs;
pub mod font;
pub mod layout;
pub mod roam;
pub mod scene;
pub mod voyage;
