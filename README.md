Usage : cargo run -- <URL> <output>
or downloader if u wanna build the bin, name it downloader
then downloader <URL> <output> (the label you want your bin to be named after)

to check if it works, take the downloaded file from the internet, compute its sha256 hash,
use this downloader, compute its sha256, and compare, if they are the same then, it works
and it works.

<img width="1330" height="722" alt="image" src="https://github.com/user-attachments/assets/9d074ec3-4a9b-4fe3-a357-6d87fdbd6fd2" />
curl takes 19s 
and this takes 10s,
not optimized though, 
also curl has other stuff to check too, though multithreaded works
