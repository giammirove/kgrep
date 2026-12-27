# Searches in eight languages

Median of 9 runs in ms, on one thread, on up to 60 MB of film subtitles for each language. Made by `make languages`.
These searches were picked to find what to improve in kgrep, so they are not a sample of everyday use.
`plain` is kgrep as translated, without the searches it adds to bgrep's.

| Language | Search | bgrep | plain | kgrep | ripgrep |
|---|---|--:|--:|--:|--:|
| Greek | <code>Σέρλοκ\|Γουάτσον\|Λονδίνο\|αστυνομία</code> | 356.7 | 273.3 | 16.1 | 15.5 |
| Greek | <code>\w+\s+Λονδίνο\s+\w+</code> | 203.3 | 209.3 | 11.2 | 15.7 |
| Greek | <code>[αειουω]{4}</code> | 258.5 | 190.8 | 24.6 | 159.6 |
| Greek | <code>\w{12,}</code> | 195.3 | 190.0 | 43.8 | 93.9 |
| Greek | <code>(καλά\|ωραία)\s+\w+</code> | 27.2 | 25.9 | 17.8 | 19.5 |
| Greek | <code>Σέρλοκ\|Γουάτσον\|Λονδίνο\|αστυνομία (ignore case)</code> | 430.2 | 406.3 | 30.9 | 32.6 |
| Chinese | <code>福尔摩斯\|华生\|伦敦\|警察局</code> | 15.1 | 14.2 | 14.6 | 15.8 |
| Chinese | <code>\w+\s*福尔摩斯\s*\w+</code> | 164.7 | 151.8 | 10.1 | 13.7 |
| Chinese | <code>[一二三四五六七八九十]{3}</code> | 138.8 | 133.2 | 24.8 | 20.8 |
| Chinese | <code>\w{20,}</code> | 169.1 | 177.9 | 26.1 | 93.5 |
| Chinese | <code>(你\|我)们\w+(吗\|吧)</code> | 47.0 | 42.8 | 39.2 | 28.2 |
| Chinese | <code>福尔摩斯\|华生\|伦敦\|警察局 (ignore case)</code> | 50.0 | 48.2 | 14.8 | 15.7 |
| German | <code>für\|über\|möglich\|müssen</code> | 19.4 | 19.8 | 14.8 | 20.5 |
| German | <code>\w+\s+München\s+\w+</code> | 14.2 | 12.3 | 12.7 | 12.5 |
| German | <code>[äöüß]{2}</code> | 112.1 | 116.0 | 22.1 | 15.7 |
| German | <code>\w{25,}</code> | 80.7 | 78.8 | 28.8 | 93.1 |
| German | <code>\b(ver\|be\|ent)\w{12,}(ung\|heit\|keit)\b</code> | 27.0 | 22.5 | 25.4 | 33.9 |
| German | <code>für\|über\|möglich\|müssen (ignore case)</code> | 30.1 | 31.4 | 16.9 | 26.2 |
| Japanese | <code>ホームズ\|ワトソン\|ロンドン\|警察</code> | 12.0 | 11.5 | 13.2 | 16.1 |
| Japanese | <code>\w+ロンドン\w+</code> | 121.6 | 119.2 | 10.0 | 14.8 |
| Japanese | <code>[ァ-ヶ]{8,}</code> | 146.5 | 119.3 | 31.5 | 207.5 |
| Japanese | <code>\w{30,}</code> | 168.7 | 184.8 | 22.7 | 100.1 |
| Japanese | <code>(私\|僕\|俺)[はがも]\w+(か\|よ\|ね)</code> | 28.6 | 27.3 | 26.6 | 22.1 |
| Japanese | <code>ホームズ\|ワトソン\|ロンドン\|警察 (ignore case)</code> | 55.6 | 52.8 | 15.3 | 15.6 |
| Arabic | <code>شرلوك\|واتسون\|لندن\|الشرطة</code> | 273.7 | 226.0 | 31.2 | 32.4 |
| Arabic | <code>\w+\s+لندن\s+\w+</code> | 206.2 | 211.0 | 9.6 | 14.6 |
| Arabic | <code>[اوي]{4}</code> | 47.1 | 48.7 | 22.5 | 41.7 |
| Arabic | <code>\w{12,}</code> | 183.9 | 185.8 | 27.2 | 92.0 |
| Arabic | <code>(هذا\|هذه)\s+\w+\s+\w+ة</code> | 91.2 | 86.9 | 34.9 | 17.8 |
| Arabic | <code>شرلوك\|واتسون\|لندن\|الشرطة (ignore case)</code> | 140.5 | 137.1 | 45.5 | 32.1 |
| Korean | <code>셜록\|왓슨\|런던\|경찰서</code> | 8.9 | 9.1 | 6.2 | 7.3 |
| Korean | <code>\w+\s+런던\w*\s+\w+</code> | 83.3 | 80.2 | 6.2 | 10.6 |
| Korean | <code>[가-깋]{3}</code> | 78.5 | 70.1 | 10.2 | 21.4 |
| Korean | <code>\w{10,}</code> | 72.1 | 70.8 | 10.6 | 41.6 |
| Korean | <code>(나\|너)는\s+\w+(요\|다)</code> | 10.5 | 9.7 | 7.0 | 12.0 |
| Korean | <code>셜록\|왓슨\|런던\|경찰서 (ignore case)</code> | 15.5 | 13.7 | 6.8 | 8.3 |
| Russian | <code>(очень\|самый)\s+\w+(ый\|ий)\b</code> | 36.2 | 37.2 | 17.5 | 19.0 |
| Russian | <code>[аеиоу]{3}</code> | 238.1 | 167.5 | 38.0 | 84.9 |
| Russian | <code>\d+(\.\d+)?\s*(руб\|долл)</code> | 203.4 | 197.9 | 16.1 | 17.7 |
| English | <code>(\w+\|\d+)-\d{3}</code> | 12.2 | 12.6 | 12.6 | 88.8 |
| English | <code>\d{1,2}(st\|nd\|rd\|th)\s+[A-Z]\w+</code> | 97.9 | 89.4 | 89.3 | 96.2 |
| English | <code>(Mr\|Mrs\|Dr)\.?\s+[A-Z]\w+\s+[A-Z]\w+</code> | 10.1 | 9.8 | 11.3 | 13.1 |
| English | <code>\d+(\.\d+)?\s*(km\|kg\|cm)\b</code> | 9.4 | 9.4 | 9.0 | 10.1 |
| English | <code>(0x)?[0-9a-f]{8,}</code> | 98.3 | 100.0 | 20.7 | 84.6 |
| English | <code>\b(un\|re)\w{10,}(ing\|ed)\b</code> | 66.3 | 54.7 | 55.5 | 81.8 |

kgrep is faster than ripgrep in 37 of 45 searches. All programs found the same number of lines.
