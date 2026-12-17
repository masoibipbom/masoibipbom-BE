# Prompt tạo video cutscene

Hướng dẫn và prompt để tạo bằng AI 16 video cutscene của game, sao cho mọi video cùng một thế giới, một tông màu và một kiểu quay. Quy cách kỹ thuật và luật ẩn thông tin lấy từ [game-rules.md](game-rules.md#âm-thanh-và-cutscene). Danh sách `cutscene.id` lấy từ [realtime-protocol.md](features/realtime-protocol.md#sự-kiện-server-gửi-xuống).

Anh trai chốt ngày 2026-12-14:

- Phong cách: **điện ảnh chân thực** (live-action dark fantasy).
- Tông màu: **đêm xanh lam + ngày vàng hổ phách**; Sói có điểm nhấn đỏ thẫm; Cặp đôi có điểm nhấn hồng.
- Âm thanh: **nhạc + tiếng động, không có lời thoại hay giọng dẫn**.
- Thêm video thứ 12 là `no_winner` cho trường hợp không ai thắng.

Anh trai chốt ngày 2026-12-15: thêm video thứ 13 là `win_fool` cho Gã hề.

Anh trai chốt ngày 2026-12-16: thêm video thứ 14 là `win_piper` cho Kẻ thổi sáo. Cùng ngày chốt thêm video thứ 15 là `win_headhunter` cho Thợ săn người, luật ở [game-rules.md](game-rules.md#mục-tiêu-của-thợ-săn-người).

Prompt viết bằng tiếng Anh vì các công cụ AI tạo video hiểu tiếng Anh chính xác nhất. Phần giải thích bằng tiếng Việt.

## 1. Quy cách bắt buộc

| Mục | Giá trị |
| --- | --- |
| Định dạng | MP4, video H.264, âm thanh AAC |
| Khung hình | Dọc 9:16, xuất cuối 720×1280 |
| Tốc độ khung | 30 fps |
| Độ dài | 5–10 giây (độ dài gợi ý cho từng video ở mục 5) |
| Dung lượng | Dưới 4 MB/file, bật faststart |
| Chữ trên hình | Không có chữ, phụ đề, logo hay watermark. FE tự hiển thị chữ nếu cần |
| Lời thoại | Không có. Chỉ nhạc nền và tiếng động |

## 2. Luật ẩn thông tin trong video

Mọi máy trong phòng đều phát cùng một video, nên video không được làm lộ điều luật chơi đang giấu:

- **Không lộ cách chết.** `dawn_deaths` dùng chung cho chết vì bị cắn, bị đầu độc hay chết theo người yêu. Không có vết cào, dấu chân sói, lọ thuốc hay vết thương.
- **Không lộ vai.** Người bị treo cổ, người chết hay người được ghép đôi đều là hình mờ, quay từ sau lưng hoặc trùm mũ. Không có đặc điểm Sói hay vật dụng của vai nào.
- **Không giống người thật.** Không quay cận mặt rõ, để không ai trong nhóm bạn thấy "nhân vật này là mình". Cách này cũng giúp AI ít bị lệch mặt giữa các video.
- **Không lộ số người chết.** `dawn_deaths` và `lynch` không đếm được số người, vì cùng một video dùng cho 1 hay nhiều người.

## 3. Bộ nhận diện chung (style bible)

### Thế giới

Một ngôi làng trung cổ hẻo lánh trên núi. Mọi video đều diễn ra ở **cùng một nơi** với các yếu tố cố định:

- Nhà gỗ sẫm màu, mái tranh phủ rêu, cửa chớp gỗ, đèn lồng treo.
- Quảng trường giữa làng lát đá, có **giếng đá** ở giữa.
- Rừng thông rậm bao quanh, núi xa phủ sương.
- Trăng tròn lớn vào ban đêm.
- Cổng làng bằng gỗ, mở ra một con đường mòn dẫn vào rừng sương (chỉ xuất hiện trong `lynch` và `no_lynch`). Video không dùng giá treo cổ hay cảnh hành quyết vì công cụ AI từ chối tạo (xem [mục 8](#8-khi-model-từ-chối-prompt)).

### Bảng màu

| Vai trò | Màu | Mã |
| --- | --- | --- |
| Nền đêm | Xanh lam nửa đêm | `#0B1426` |
| Đêm, mảng giữa | Xanh lam sâu | `#1C3A5E` |
| Ánh trăng | Bạc lạnh | `#C9D6E3` |
| Ánh sáng ngày, đuốc, đèn lồng | Hổ phách | `#E8A33D` |
| Nắng sớm | Vàng ấm | `#F4C97A` |
| Bình minh u ám | Đào nhạt | `#F2B48C` |
| Sói (chỉ là điểm nhấn: mắt, ánh trăng nhuốm đỏ) | Đỏ thẫm | `#8B1E2D` |
| Cặp đôi (chỉ là điểm nhấn: sợi chỉ, ánh nến) | Hồng hoa hồng | `#E57A9A` |
| Gỗ, đất | Nâu gỗ cũ | `#5A4632` |
| Sương | Xám sương | `#8C96A3` |

Quy tắc: cảnh đêm chủ yếu là xanh lam, chỉ có nguồn sáng (đèn, đuốc) là hổ phách. Cảnh ngày chủ yếu là hổ phách, bóng đổ ngả xanh. Đỏ và hồng chỉ dùng làm điểm nhấn nhỏ, không phủ cả khung hình (trừ `win_werewolves` và `win_lovers`).

### Nhân vật

- **Dân làng:** áo choàng len thô màu nâu và xám, trùm mũ, quay từ sau lưng, từ xa hoặc thành hình bóng. Không cận mặt.
- **Sói:** một con ma sói lớn, lông xám đen bết, **mắt đỏ thẫm phát sáng**, luôn nửa người chìm trong bóng tối. Không bao giờ thấy rõ toàn thân dưới ánh sáng.
- **Thợ săn:** hình bóng người đội mũ rộng vành, cầm súng săn kíp cổ.

### Máy quay và hậu kỳ

Ống kính anamorphic 35mm, độ sâu trường ảnh nông, hạt phim 35mm nhẹ, sương khói thể tích. Máy quay chuyển động **chậm và có chủ đích** (đẩy vào chậm, lia chậm, cần cẩu nâng chậm). Không rung tay, không cắt cảnh nhanh.

Gợi ý chuyển cảnh: 0,3 giây đầu hiện lên từ màu `#0B1426` và 0,5 giây cuối mờ về `#0B1426`. Như vậy FE chuyển vào và ra khỏi video mượt. Đây là gợi ý, anh trai có thể bỏ.

### Khối style dán vào mọi prompt

Dán **nguyên văn** khối dưới đây vào đầu mọi prompt, không sửa chữ nào. Chỉ phần mô tả cảnh (mục 5) thay đổi giữa các video.

```text
STYLE: Cinematic live-action dark fantasy, photorealistic, shot on ARRI Alexa with a 35mm anamorphic lens, shallow depth of field, subtle 35mm film grain, soft volumetric fog. Color grade: deep midnight blue (#0B1426, #1C3A5E) shadows and cool silver moonlight (#C9D6E3) at night; warm amber (#E8A33D) and soft gold (#F4C97A) light from lanterns, torches and daylight. Low-key lighting, deep shadows, restrained saturation. Slow, deliberate camera movement. Vertical 9:16 composition.
WORLD: A remote medieval mountain village of dark timber houses with moss-covered thatched roofs, wooden shutters and hanging lanterns, a cobblestone central square with an old stone well, surrounded by dense pine forest and misty mountains.
PEOPLE: Villagers wear coarse brown and grey wool hooded cloaks, seen from behind, from a distance or as silhouettes; faces never visible.
AUDIO: Orchestral score and natural sound effects only. No dialogue, no voice, no narration, no singing.
VIDEO LENGTH: 15 seconds.
```

### Negative prompt chung

Công cụ nào có ô negative prompt thì dán khối này. Công cụ không có ô riêng thì thêm vào cuối prompt sau chữ `Avoid:`.

```text
text, letters, subtitles, captions, watermark, logo, modern objects, cars, electric lights, power lines, cartoon, anime, illustration, 3D render look, video game graphics, close-up faces, identifiable faces, distorted hands, extra limbs, horizontal framing, oversaturated colors, neon colors, fast cuts, shaky camera, dialogue, voice-over
```

## 4. Quy trình để video không bị lệch

1. **Tạo ảnh tham chiếu trước.** Dùng AI tạo ảnh với khối style ở trên để làm 3 ảnh dọc 9:16: (a) làng ban đêm nhìn từ đồi, (b) quảng trường có giếng ban ngày, (c) con ma sói nửa chìm trong bóng tối. Chọn ảnh ưng nhất và giữ lại.
2. **Dựng video từ ảnh (image-to-video)** khi công cụ hỗ trợ: dùng ảnh (a) cho video đêm, ảnh (b) cho video ngày, ảnh (c) cho video có Sói. Làm vậy thì làng và Sói giữ đúng một hình dạng.
3. **Cố định thiết lập.** Cùng một công cụ, cùng một model, cùng tỉ lệ 9:16, cùng độ phân giải. Công cụ có `seed` thì dùng một seed cho cả bộ.
4. **Dán khối style nguyên văn** và negative prompt chung cho mọi video.
5. **Tạo nhiều bản rồi chọn.** Mỗi video tạo 3–4 bản, chọn bản hợp tông nhất với các video đã chọn trước. Xếp các video cạnh nhau để so.
6. **Chỉnh màu đồng bộ lần cuối.** Áp **một LUT/preset màu** giống nhau cho cả 16 video (ví dụ trong CapCut hoặc DaVinci Resolve) để xóa chênh lệch nhỏ còn lại.
7. **Âm thanh.** Công cụ không tự sinh tiếng thì ghép nhạc và tiếng động theo dòng `Audio` của từng video. Giữ âm lượng các video ngang nhau, khoảng −14 LUFS.

## 5. Prompt từng video

Mỗi prompt đầy đủ gồm: khối style ở mục 3, rồi phần `SCENE` dưới đây, rồi negative prompt chung.

### 5.1 `night_falls`: màn đêm buông xuống

- **Khi phát:** đầu mỗi đêm.
- **Độ dài gợi ý:** 8 giây.
- **Cảm giác:** yên tĩnh chuyển sang bất an.

```text
SCENE: Dusk over the village seen from a hillside. The last amber sunlight slips behind the mountains and the sky shifts from gold to deep midnight blue. Wooden shutters close one by one and lanterns go out across the village. A huge full moon rises above the pine forest and fog creeps into the empty square. Slow crane-down and push-in toward the square. Ends in silver moonlight and darkness.
Audio: wind through pines, shutters closing, crickets, a low cello drone; a single distant wolf howl in the final second.
```

### 5.2 `dawn_no_death`: trời sáng, không ai chết

- **Khi phát:** sáng ra mà đêm qua không ai chết.
- **Độ dài gợi ý:** 7 giây.
- **Cảm giác:** nhẹ nhõm.

```text
SCENE: First light over the mountains. Warm golden sunlight spills over the rooftops and burns away the fog in the square. Shutters swing open and hooded villagers, seen from behind, step out into the square and gather calmly around the stone well. Slow push-in toward the sunlit square.
Audio: a rooster crowing, birdsong, a gentle hopeful string melody.
```

### 5.3 `dawn_deaths`: trời sáng, có người chết

- **Khi phát:** sáng ra mà đêm qua có người chết. Dùng chung cho mọi cách chết.
- **Độ dài gợi ý:** 8 giây.
- **Cảm giác:** nặng nề, tang tóc.
- **Lưu ý:** không vết thương, không dấu chân sói, không lọ thuốc, không đếm được số người chết.

```text
SCENE: A cold, grey-amber dawn with heavy fog. Hooded villagers, seen from behind, stand still in a loose circle in the square, heads bowed. In the foreground a dropped lantern lies on the cobblestones, its flame dying. A flock of crows lifts from a rooftop into the pale sky. Nothing in the frame shows how anyone died. Slow lateral dolly past the mourners.
Audio: a single deep church bell toll, crows cawing, low somber strings.
```

### 5.4 `lynch`: dân làng treo cổ một người

- **Khi phát:** kết quả bỏ phiếu treo cổ được một người.
- **Độ dài gợi ý:** 8 giây.
- **Cảm giác:** căng thẳng rồi lặng đi.
- **Cách thể hiện:** người bị loại bước ra khỏi cổng làng, đi vào màn sương và không trở lại. Không có cảnh hành quyết, vì bản cũ (giá treo cổ, thòng lọng) bị công cụ AI từ chối.
- **Lưu ý:** người bị loại trùm mũ, quay sau lưng, không có đặc điểm Sói.

```text
SCENE: Sunset in the village square, the sky burning amber. A crowd of hooded villagers holding torches parts in silence, forming a path toward the wooden village gate. A single hooded figure, seen only from behind, walks slowly and alone through the parted crowd, out through the open gate and onto a forest path, disappearing into the thick blue fog. Two villagers swing the heavy wooden gate shut. The lantern hanging on the gate flickers and goes out. Slow push-in from behind the crowd toward the closing gate.
Audio: a slow, solemn drumbeat, murmuring crowd, footsteps on gravel, the heavy gate closing with a deep wooden thud, then silence with only the wind.
```

### 5.5 `no_lynch`: không treo ai

- **Khi phát:** bỏ phiếu hòa hoặc không ai bị treo.
- **Độ dài gợi ý:** 6 giây.
- **Cảm giác:** bế tắc, bất an.

```text
SCENE: Dusk in the village square. The torch-bearing crowd stands undecided near the open wooden village gate, then slowly breaks apart and walks away in different directions, torches lowering. No one passes through the gate. The empty forest path beyond the gate fades into fog. Slow push-in toward the empty gateway as the light fades to blue.
Audio: crowd murmurs fading away, the gate creaking in the wind, one unresolved low note.
```

### 5.6 `hunter_shot`: Thợ săn bắn

- **Khi phát:** Thợ săn chết ban ngày và kéo một người chết theo. Chết ban đêm thì không phát.
- **Độ dài gợi ý:** 6 giây.
- **Cảm giác:** kịch tính, dứt khoát.
- **Lưu ý:** không chiếu người bị bắn.

```text
SCENE: Night, fog in the square. A wounded hunter in a wide-brimmed hat, seen only as a silhouette from behind, drops to one knee and raises an old flintlock hunting musket toward the darkness. The muzzle flash bursts in warm amber, lighting the fog for an instant, and the smoke drifts across the moon. The camera follows the direction of the shot into the misty darkness, where nothing is visible.
Audio: tense heartbeat, the musket hammer clicking, a loud echoing gunshot across the mountains, then ringing silence.
```

### 5.7 `cupid_pair`: Cupid ghép đôi

- **Khi phát:** sau khi Cupid ghép đôi ở đêm 1.
- **Độ dài gợi ý:** 7 giây.
- **Cảm giác:** huyền ảo, lãng mạn giữa đêm tối.
- **Lưu ý:** không có người, không lộ ngôi nhà nào là của ai.

```text
SCENE: The moonlit village at night, fog drifting between the houses. A glowing golden arrow streaks silently across the sky above the rooftops, then splits into two soft rose-pink (#E57A9A) threads of light. The threads drift down and slip through two different shuttered windows far apart in the village, which glow faintly pink for a moment and then darken. No people visible. Slow pan following the threads.
Audio: soft harp glissando, a delicate chime, a slow double heartbeat.
```

### 5.8 `lover_died`: một người yêu chết theo

- **Khi phát:** một người trong cặp đôi chết làm người kia chết theo.
- **Độ dài gợi ý:** 7 giây.
- **Cảm giác:** đau buồn, lặng lẽ.
- **Lưu ý:** không có người, không lộ ai là cặp đôi.

```text
SCENE: Close-up of two candles side by side on a weathered wooden windowsill at night, both flames glowing soft rose-pink against the blue moonlight outside. A thin rose-pink thread of light connects the two flames. One flame flickers and goes out; the thread snaps and fades; moments later the second flame trembles and dies too, leaving two thin trails of smoke in the moonlight.
Audio: a music box melody that slows down and stops, a fading heartbeat, silence.
```

### 5.9 `win_werewolves`: Sói thắng

- **Khi phát:** ván kết thúc, phe Sói thắng.
- **Độ dài gợi ý:** 10 giây.
- **Cảm giác:** u ám, đáng sợ, chiến thắng của bóng tối.

```text
SCENE: Night over the empty village. The full moon turns a deep blood red (#8B1E2D) behind thin clouds. Doors hang open and swing in the wind, lanterns lie extinguished in the empty square. On the hillside above the village, the large dark-grey werewolf with glowing crimson eyes, half-hidden in shadow, lifts its head and howls; more pairs of crimson eyes appear in the pine forest behind it. Slow pull-back and crane-up revealing the silent village under the red moon.
Audio: a chorus of wolf howls, deep brass, a slow ominous drumbeat, wind.
```

### 5.10 `win_village`: Dân làng thắng

- **Khi phát:** ván kết thúc, phe Dân thắng.
- **Độ dài gợi ý:** 10 giây.
- **Cảm giác:** chiến thắng, ấm áp, giải thoát.

```text
SCENE: Sunrise floods the village with warm golden light (#F4C97A) and the last fog lifts from the square. Hooded villagers, seen from behind and in silhouette against the sun, raise their torches and hands in celebration around the stone well. Shutters open everywhere, a flock of white doves rises into the clear morning sky. Slow crane-up revealing the whole sunlit village and mountains.
Audio: joyful church bells, cheering crowd from a distance, triumphant folk strings and drums.
```

### 5.11 `win_lovers`: Cặp đôi thắng

- **Khi phát:** ván kết thúc, cặp đôi (phe thứ ba) thắng.
- **Độ dài gợi ý:** 10 giây.
- **Cảm giác:** lãng mạn, cay đắng (làng đã vắng).
- **Lưu ý:** hai hình bóng không có mặt và không phân biệt được giới tính hay vai.

```text
SCENE: Dawn over the deserted village, soft peach and rose light (#F2B48C, #E57A9A) mixing with the fading blue night. Two hooded silhouettes, seen from behind, walk hand in hand away from the empty square along a forest path toward the rising sun. A faint rose-pink thread of light glows between their joined hands. Slow tracking shot behind them, then a slow pull-back as they disappear into the golden haze.
Audio: warm romantic strings with a gentle melancholic undertone, birdsong, soft footsteps.
```

### 5.12 `no_winner`: không ai thắng

- **Khi phát:** ván kết thúc mà không ai thắng (mọi người chết cùng lúc, hoặc quản trò bấm `end_game`).
- **Độ dài gợi ý:** 8 giây.
- **Cảm giác:** trống rỗng, hoang vắng.

```text
SCENE: A colourless grey dawn. The village is completely empty and silent, thick fog fills the square around the stone well. A single lantern hanging by a door flickers and goes out. No people, no wolves, nothing moves except the drifting fog. Very slow push-in toward the well as the image fades into midnight blue (#0B1426).
Audio: wind, a distant creaking door, one long low drone fading into silence.
```

### 5.13 `win_fool`: Gã hề thắng

- **Khi phát:** ván kết thúc vì làng treo cổ Gã hề. Phát ngay sau `lynch` (và `lover_died` nếu có).
- **Độ dài gợi ý:** 8 giây.
- **Cảm giác:** tinh quái, rờn rợn, cả làng vừa bị lừa.
- **Lưu ý:** Gã hề chỉ là bóng người nhìn từ sau lưng, không lộ mặt và không nhắc tới cách chết.

```text
SCENE: Golden dusk in the empty village square, warm amber light (#F4C97A) with long blue shadows. A lone hooded silhouette in a jester's cap with small bells, seen from behind, stands on the edge of the stone well and takes a slow theatrical bow toward the dark, silent houses. Playing cards and scraps of coloured paper swirl up around the figure in the wind, lanterns flare to life one by one. The figure spins once and dissolves into the drifting fog, leaving only the jester's cap resting on the well. Slow push-in toward the cap.
Audio: a crooked music-box waltz, tiny jingling bells, a faint echoing chuckle, wind, one last bell chime.
```

### 5.14 `win_piper`: Kẻ thổi sáo thắng

- **Trạng thái (2026-12-16):** đã có video, dài 10,03 giây, server chờ 11 giây.
- **Khi phát:** ván kết thúc vì mọi người khác còn sống đều đã bị mê hoặc.
- **Độ dài gợi ý:** 10 giây.
- **Cảm giác:** thôi miên, đẹp mà rợn người, cả làng đi theo tiếng sáo.
- **Lưu ý:** Kẻ thổi sáo chỉ là bóng người nhìn từ sau lưng. Dân làng đi thành đoàn chìm trong sương, không đếm được số người. Dấu hiệu mê hoặc là sợi sáng vàng nhạt `#F4C97A`, không dùng đỏ (của Sói) hay hồng (của Cặp đôi).

```text
SCENE: Deep blue night in the foggy village square under a huge full moon. A lone hooded piper in a long tattered cloak, seen only from behind as a silhouette, walks slowly past the old stone well playing a slender wooden flute. Thin glowing ribbons of soft gold light (#F4C97A) drift out of the flute like visible music and curl through the fog toward the houses. Doors open by themselves, and hooded villagers, seen from behind, step out in a dreamlike trance, each with a faint golden thread of light floating around their shoulders. They follow the piper in one long slow procession whose end is lost in the fog, along the forest path into the pine trees. The lanterns go dark one by one as the procession passes, until only the drifting golden ribbons remain above the empty square. Slow tracking shot behind the piper, then a slow crane-up revealing the procession vanishing into the misty forest.
Audio: a haunting solo wooden flute melody, hypnotic and slow, soft footsteps moving in perfect unison, a low string drone, wind through the pines; the flute fades into the distance and ends on one unresolved note.
```

### 5.15 `win_headhunter`: Thợ săn người thắng

- **Trạng thái (2026-12-16):** đã có video dài 10,03 giây, tạo từ prompt dưới đây. Server chờ 11 giây.
- **Khi phát:** ván kết thúc vì làng treo cổ đúng mục tiêu của Thợ săn người. Phát sau `lynch` (và `lover_died`, `hunter_shot` nếu có).
- **Độ dài gợi ý:** 10 giây, chia ba cảnh 4, 3 và 3 giây (anh trai chốt ngày 2026-12-16). Khi dán khối style thì sửa dòng `VIDEO LENGTH` thành `10 seconds`.
- **Cảm giác:** lạnh lùng, tính toán, xong việc thì nhận tiền, cả làng không hề hay biết.
- **Bối cảnh:** trong quán rượu của làng, thay cho cảnh quảng trường ở bản đầu (anh trai chốt ngày 2026-12-16). Quán là một ngôi nhà trong cùng ngôi làng: gỗ sẫm, đèn lồng, sương xanh ngoài cửa sổ.
- **Ngoại hình:** Thợ săn người có tóc trắng dài, nửa trên buộc ra sau, không đội mũ trùm (anh trai chốt ngày 2026-12-16, lấy cảm hứng từ Geralt of Rivia). Prompt chỉ tả tóc, không ghi tên nhân vật.
- **Bản thử đầu bị lỗi (anh trai báo ngày 2026-12-16):** người đưa tiền đặt túi xuống rồi tự lấy lại, Thợ săn người với tay vào chỗ trống, tờ giấy cháy ở góc không chạm lửa. Bản dưới đây tách ba cảnh, mỗi cảnh một hành động và một bàn tay: giấy cháy từ đúng góc chạm nến, tay người đưa tiền rời khung hình trước khi Thợ săn người lấy túi.
- **Lưu ý:** Thợ săn người quay lưng về máy quay, người đưa tiền chìm trong bóng tối dưới mũ trùm. Chân dung trên giấy không có mặt, không có chữ. Không nhắc tới cách chết và không có vũ khí.

```text
SCENE: Night inside the village's small old tavern: dark timber beams, rough wooden tables, hanging lanterns, a low stone hearth, pipe smoke drifting through warm amber light (#E8A33D), cold blue moonlit fog (#1C3A5E) at the small windows. Main character: a lean, broad-shouldered bounty hunter with long straight ash-white hair falling past the shoulders, the upper half tied back with a leather cord, hood down, wearing a long charcoal-black leather coat with a high collar and black leather gloves. The bounty hunter sits at a small corner table, always seen from behind, face never visible. On the table: one lit candle standing in a wide pewter dish, nothing else. Three calm shots joined by slow cuts, one single action per shot.
Shot 1 (0-4 s): Medium shot over the bounty hunter's shoulder, the long white hair clearly visible in the candlelight, a few hooded villagers drinking by the hearth in the blurred background with their backs turned. The bounty hunter's right hand holds an old parchment by its top edge, showing a simple painted portrait of an anonymous hooded figure with no facial features. Its bottom corner is already touching the candle flame. Fire starts only at that one corner, exactly where the flame touches it, and climbs upward from there; the top edge and the other corners stay whole and unburned. The shot ends while the parchment is still burning in the hand.
Shot 2 (4-7 s): Same table, same angle, the parchment gone, only ash in the pewter dish. The bounty hunter sits completely still, both hands out of frame. One heavy brown leather pouch of gold coins is already at the center of the table, under the gloved hand of a hooded stranger sitting on the dark opposite side, face lost in shadow. The hand opens, lets go and slides back into the darkness empty, leaving the frame completely. The pouch stays on the table, full and motionless.
Shot 3 (7-10 s): Close shot of the same pouch resting alone in the center of the table beside the candle, the stranger gone. Only the bounty hunter's black-gloved right hand enters, from the bottom of the frame, closes firmly around the pouch and carries it toward the camera, out of the bottom of the frame. The table is left empty except for the candle and the ash, and the candle goes out with a thin ribbon of smoke.
Audio: soft clinking of wooden cups, a creaking chair, a crackling hearth, soft hiss of burning paper, a slow cold low cello motif, the heavy clink of coins as the pouch is lifted; everything fades out and one deep bell note closes the scene.
```

Negative prompt thêm: `pouch moving by itself, pouch disappearing, two pouches, stranger taking the pouch back, empty hand closing on nothing, two hands on the pouch, fire starting at the top of the parchment, fire away from the candle, several fires, parchment burning all at once, short hair, dark hair, hood over the hair`.

### 5.16 `holy_water`: có người chết vì nước thánh

- **Trạng thái (2026-12-17):** anh trai đã tạo video bằng prompt này: 720×1280, 10,03 giây, 6,97 MB. Server chờ 11 giây.
- **Khi phát:** Mục Sư vẩy nước thánh giữa pha thảo luận. Trúng hay trượt đều phát cùng video này. Sau đó có thể là `lover_died`, `hunter_shot` hoặc cutscene thắng.
- **Độ dài gợi ý:** 10 giây, chia ba cảnh 4, 3 và 3 giây. Khi dán khối style thì sửa dòng `VIDEO LENGTH` thành `10 seconds`.
- **Cảm giác:** đang cãi nhau thì sững lại, linh thiêng mà lạnh người.
- **Cách thể hiện:** đám đông cãi nhau, nước vàng bay qua rồi lóe sáng, sáng tan thì còn lại một áo choàng rỗng. Chỗ lóe sáng che lúc chuyển cảnh, nên công cụ AI không phải vẽ người biến mất.
- **Lưu ý:** làng không được biết người chết là Mục Sư hay người bị vẩy, nên:
  - Không thấy người vẩy, bàn tay hay bình nước. Cảnh 2 không có người.
  - Không cho thấy nước trúng ai. Giọt nước rơi đều trên đá lẫn áo choàng.
  - Áo choàng là áo nâu như mọi dân làng, không phải áo trắng kem viền vàng trên thẻ Mục Sư.
  - Áo không bốc khói hay cháy, vì dễ bị hiểu là Sói bị nước thánh thiêu.

```text
SCENE: Late afternoon in the village square, low warm amber sunlight (#E8A33D) through thin mist, long blue shadows (#1C3A5E) on the cobblestones. Three calm shots joined by slow cuts, one single action per shot.
Shot 1 (0-4 s): Medium-wide shot at shoulder height from behind a loose crowd of villagers in identical plain brown and grey hooded cloaks, gathered around the old stone well in a heated argument. Hooded heads turn sharply from one to another, shoulders lean in, cloaks sway. Slow push-in toward the well.
Shot 2 (4-7 s): Extreme slow motion, low close shot just above the cobblestones at the foot of the well, nobody in frame. A thin ribbon of clear water is already in the air, crossing the frame from left to right and breaking into separate droplets. Each droplet catches the sun and glows soft gold (#F4C97A) from within. The first droplets touch the stones, and a soft white-gold light blooms from the ground until it fills the entire frame.
Shot 3 (7-10 s): The white-gold light fades to reveal the same square, completely still. High three-quarter view looking down: one empty plain brown hooded cloak lies flat on the wet cobblestones beside the well, hood collapsed, nothing inside it. At the top edge of the frame the villagers stand motionless in a wide half circle, only the hems of their cloaks and their boots visible. Tiny golden droplets are scattered evenly over the stones and the wool, and their glow fades one by one. Very slow push-in toward the cloak as the sunlight cools to midnight blue (#0B1426).
Audio: overlapping crowd murmurs with no distinct words, rising in tension; the murmurs cut off and one shimmering high string note swells as the water crosses the air; a single crystalline splash, then a deep church bell toll; near silence, only soft wind and one low cello note fading out.
```

Negative prompt thêm: `visible thrower, hand throwing water, bottle, flask, white robe, priest, cross, water hitting a person, person inside the cloak, person vanishing, several empty cloaks, smoke from the cloak, flames, rain, flood, wolf, animal, fur, claws`.

Chọn bản tạo được theo các điểm sau: không thấy ai vẩy; chỉ có đúng một áo choàng, nằm phẳng và rỗng; giếng và quảng trường ở cảnh 1 và cảnh 3 là một chỗ. Công cụ cho nhập ảnh đầu thì dùng ảnh (b) ở [mục 4](#4-quy-trình-để-video-không-bị-lệch) cho cảnh 1.

## 6. Xuất file đúng quy cách

Sau khi chỉnh màu và ghép âm, xuất bằng `ffmpeg` để đúng định dạng, đúng kích thước và dưới 4 MB:

```bash
ffmpeg -i input.mp4 \
  -vf "scale=720:1280:force_original_aspect_ratio=increase,crop=720:1280,fps=30" \
  -c:v libx264 -profile:v high -pix_fmt yuv420p -crf 23 -maxrate 2800k -bufsize 5600k \
  -c:a aac -b:a 128k -ac 2 \
  -movflags +faststart \
  night_falls.mp4
```

- `maxrate 2800k` cộng âm thanh 128 kbps giữ video 10 giây ở khoảng 3,7 MB, dưới mức 4 MB. File vẫn vượt 4 MB thì giảm `-maxrate` xuống `2400k`.
- Đọc độ dài và kiểm tra quy cách:

```bash
ffprobe -v error -show_entries format=duration,size:stream=codec_name,width,height,r_frame_rate -of compact night_falls.mp4
```

## 7. Checklist cho từng video

- [ ] Dọc 720×1280, 30 fps, H.264 + AAC, có faststart, dưới 4 MB, dài 5–10 giây.
- [ ] Đã dán khối style nguyên văn và negative prompt chung.
- [ ] Đúng làng, đúng bảng màu; đặt cạnh các video khác không bị lệch tông.
- [ ] Không có chữ, logo, watermark, lời thoại.
- [ ] Không cận mặt; không lộ cách chết, vai hay số người chết (mục 2).
- [ ] Âm lượng ngang các video khác.

## 8. Khi model từ chối prompt

Bộ lọc nội dung của công cụ AI đọc **toàn bộ** chữ, kể cả negative prompt. Ví dụ, prompt `lynch` bản đầu (giá treo cổ, thòng lọng, sập ván) đã bị từ chối với lý do "nội dung gây hại".

- **Tránh các từ:** gallows, noose, hanging, execution, execute, corpse, dead body, blood, gore, wound, kill, murder, bite, poison, weapon pointed at a person. Đừng đưa chúng vào cả negative prompt.
- **Thay hành động bằng biểu tượng:** ngọn nến tắt, đèn lồng tắt, cánh cổng đóng lại, đàn quạ bay lên, bóng người đi vào sương, khăn trắng phủ, ghế trống.
- **Prompt có súng hoặc Sói** (`hunter_shot`, `win_werewolves`) mà bị chặn thì:
  - `hunter_shot`: bỏ chữ "wounded"; tả "a weary hunter raises an old hunting musket toward the sky, a bright amber flash lights the fog". Không nhắm vào người.
  - `win_werewolves`: bỏ "blood red", thay bằng "a deep crimson-tinted moon".
- Sửa prompt thì cập nhật luôn file này, để bộ prompt luôn là bản chạy được.

## 9. Còn chờ quyết định

- **Tên file:** gợi ý đặt trùng `cutscene.id`, ví dụ `night_falls.mp4`. Video nằm ở repo FE. GIẢ ĐỊNH, cần anh trai xác nhận.
- **Thời lượng thật:** xuất xong thì gửi độ dài từng file (đọc bằng `ffprobe` ở mục 6). Server dùng số này để chờ hết cutscene rồi mới chuyển pha. Đã đo bộ video ngày 2026-12-14 và cập nhật `Cutscene::secs`; bảng ở [realtime-protocol.md](features/realtime-protocol.md#hành-vi-đã-triển-khai-m31). Đổi video thì đo lại và sửa bảng đó. `win_fool` thêm và đo ngày 2026-12-15.
