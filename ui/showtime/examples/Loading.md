# Loading and errors

A page's own state in its own place: loading while its data comes, and the reason when it didn't open.

A pressed control whose action is still with the game shows it in its own place too (`.st-acting`): dimmed a little, with a soft line moving along a button's foot, and no second press.

Loading shows only once a page has taken longer than a blink (AFM waits 250 ms), with the seconds once it runs long. An error names what didn't open, says why in plain words and offers the ways on (try again, back, report it). Neither is ever a toast over another page.

Needs: `showtime.css` and Archivo from Google Fonts.
