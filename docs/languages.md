# Searches in eight languages

Median of 9 runs in ms, on one thread, on up to 60 MB of film subtitles for each language. Made by `make languages`.
These searches were picked to find what to improve in kgrep, so they are not a sample of everyday use.
`plain` is kgrep as translated, without the searches it adds to bgrep's.

| Language | Search | bgrep | plain | kgrep | ripgrep |
|---|---|--:|--:|--:|--:|
| Greek | <code>Σέρλοκ\|Γουάτσον\|Λονδίνο\|αστυνομία</code> | 350.9 | 279.0 | 13.7 | 15.4 |
| Greek | <code>\w+\s+Λονδίνο\s+\w+</code> | 198.7 | 196.0 | 8.5 | 11.2 |
| Greek | <code>[αειουω]{4}</code> | 246.4 | 181.1 | 22.8 | 156.0 |
| Greek | <code>\w{12,}</code> | 189.0 | 182.6 | 42.0 | 89.6 |
| Greek | <code>(καλά\|ωραία)\s+\w+</code> | 26.1 | 25.7 | 17.0 | 17.8 |
| Greek | <code>Σέρλοκ\|Γουάτσον\|Λονδίνο\|αστυνομία (ignore case)</code> | 443.7 | 386.2 | 23.8 | 31.6 |
| Chinese | <code>福尔摩斯\|华生\|伦敦\|警察局</code> | 11.4 | 10.2 | 11.8 | 13.5 |
| Chinese | <code>\w+\s*福尔摩斯\s*\w+</code> | 160.4 | 143.7 | 7.0 | 11.4 |
| Chinese | <code>[一二三四五六七八九十]{3}</code> | 141.2 | 125.7 | 20.5 | 20.0 |
| Chinese | <code>\w{20,}</code> | 175.5 | 191.4 | 25.0 | 92.6 |
| Chinese | <code>(你\|我)们\w+(吗\|吧)</code> | 44.3 | 42.8 | 39.1 | 27.9 |
| Chinese | <code>福尔摩斯\|华生\|伦敦\|警察局 (ignore case)</code> | 49.9 | 49.0 | 13.4 | 14.9 |
| German | <code>für\|über\|möglich\|müssen</code> | 18.1 | 17.5 | 12.9 | 17.4 |
| German | <code>\w+\s+München\s+\w+</code> | 11.1 | 10.5 | 10.5 | 8.3 |
| German | <code>[äöüß]{2}</code> | 112.9 | 116.5 | 21.8 | 14.9 |
| German | <code>\w{25,}</code> | 78.2 | 77.3 | 25.6 | 90.8 |
| German | <code>\b(ver\|be\|ent)\w{12,}(ung\|heit\|keit)\b</code> | 24.8 | 22.4 | 24.6 | 34.3 |
| German | <code>für\|über\|möglich\|müssen (ignore case)</code> | 28.8 | 29.2 | 14.9 | 25.3 |
| Japanese | <code>ホームズ\|ワトソン\|ロンドン\|警察</code> | 8.1 | 7.9 | 12.2 | 11.9 |
| Japanese | <code>\w+ロンドン\w+</code> | 127.9 | 116.8 | 8.4 | 11.0 |
| Japanese | <code>[ァ-ヶ]{8,}</code> | 146.5 | 118.5 | 30.1 | 206.0 |
| Japanese | <code>\w{30,}</code> | 167.3 | 182.1 | 21.8 | 99.7 |
| Japanese | <code>(私\|僕\|俺)[はがも]\w+(か\|よ\|ね)</code> | 27.0 | 25.2 | 26.1 | 21.4 |
| Japanese | <code>ホームズ\|ワトソン\|ロンドン\|警察 (ignore case)</code> | 53.9 | 50.8 | 13.0 | 14.3 |
| Arabic | <code>شرلوك\|واتسون\|لندن\|الشرطة</code> | 270.9 | 224.0 | 30.2 | 30.7 |
| Arabic | <code>\w+\s+لندن\s+\w+</code> | 206.2 | 208.4 | 9.2 | 11.3 |
| Arabic | <code>[اوي]{4}</code> | 46.6 | 44.9 | 20.1 | 39.9 |
| Arabic | <code>\w{12,}</code> | 180.7 | 183.7 | 25.6 | 90.1 |
| Arabic | <code>(هذا\|هذه)\s+\w+\s+\w+ة</code> | 89.7 | 84.0 | 31.8 | 15.4 |
| Arabic | <code>شرلوك\|واتسون\|لندن\|الشرطة (ignore case)</code> | 138.7 | 134.9 | 44.0 | 30.1 |
| Korean | <code>셜록\|왓슨\|런던\|경찰서</code> | 10.4 | 9.6 | 6.7 | 6.4 |
| Korean | <code>\w+\s+런던\w*\s+\w+</code> | 82.0 | 80.5 | 5.6 | 10.3 |
| Korean | <code>[가-깋]{3}</code> | 76.4 | 69.4 | 9.1 | 21.2 |
| Korean | <code>\w{10,}</code> | 71.1 | 69.0 | 9.1 | 38.7 |
| Korean | <code>(나\|너)는\s+\w+(요\|다)</code> | 8.9 | 9.0 | 7.4 | 10.0 |
| Korean | <code>셜록\|왓슨\|런던\|경찰서 (ignore case)</code> | 14.1 | 12.6 | 6.2 | 7.2 |
| Russian | <code>(очень\|самый)\s+\w+(ый\|ий)\b</code> | 38.6 | 36.6 | 15.9 | 17.1 |
| Russian | <code>[аеиоу]{3}</code> | 245.5 | 184.4 | 35.5 | 87.4 |
| Russian | <code>\d+(\.\d+)?\s*(руб\|долл)</code> | 206.5 | 209.2 | 14.5 | 16.1 |
| English | <code>(\w+\|\d+)-\d{3}</code> | 11.0 | 10.3 | 11.8 | 90.6 |
| English | <code>\d{1,2}(st\|nd\|rd\|th)\s+[A-Z]\w+</code> | 102.9 | 94.6 | 95.8 | 105.8 |
| English | <code>(Mr\|Mrs\|Dr)\.?\s+[A-Z]\w+\s+[A-Z]\w+</code> | 7.7 | 8.7 | 7.5 | 12.8 |
| English | <code>\d+(\.\d+)?\s*(km\|kg\|cm)\b</code> | 6.7 | 6.7 | 6.0 | 7.9 |
| English | <code>(0x)?[0-9a-f]{8,}</code> | 101.7 | 101.4 | 20.3 | 84.0 |
| English | <code>\b(un\|re)\w{10,}(ing\|ed)\b</code> | 68.6 | 56.5 | 57.0 | 86.6 |

kgrep is faster than ripgrep in 36 of 45 searches. All programs found the same number of lines.
