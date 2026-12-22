---
status: open
type: epic
priority: 1
parent: 0uix
deps: []
owner:
github: 100
---

# [Kỹ năng] Nga My: kỹ năng đến 9x theo bản gốc

## Bối cảnh

So sánh các skill Nga My đến cấp 9x với bản gốc. Bảng dữ liệu phần lớn dùng được, lỗi chính nằm ở code:

- Server không bao giờ tung ba skill con 243, 329 và 331.
- Skill băng thiếu điểm Nội công, và làm chậm quái 54 frame dù dữ liệu ghi 0.
- Vùng trúng của skill vùng và vòng sáng nhỏ hơn bản gốc.
- Hồi máu 93 và các bị động 77, 79, 92, 252 dùng số viết cứng.

Cột "Mình" trong các bảng dưới đây là kết quả đọc code của PR #92 (nay đã merge) ngày 2026-12-22, chưa chạy game. "BK" là logic đọc từ `re/dump/jx_linux_y`. Giá trị trong bảng và Lua chưa được xác nhận với bảng skill 6.0.

Số viết dạng a / b / c là cấp 1 / 10 / 20.

## Quyết định (chốt 2026-12-22)

1. Các lỗi ở code dùng chung (điểm Nội công cho băng sát, thời gian làm chậm, phạm vi vùng và vòng sáng) sửa cho **mọi phái**, vì bản gốc dùng một hàm cho tất cả.
2. Chỉ bỏ phần cộng tự thêm của 77, 79, 86, 92 và 252. Các id khác trong cùng danh sách thuộc phái khác và giữ nguyên.
3. Giữ số liệu hiện có, trừ khi file 6.0 khác. Riêng ReqLevel của 328, 329, 331, 332 đổi thành 80.

## Giá trị skill tấn công

| Skill | Vật lý % | Băng sát | Ngũ hành % | Chí mạng % | Mana | Tầm đánh (px) | Tốc độ missile |
|---|---|---|---|---|---|---|---|
| 85 Nhất Diệp Tri Thu | 30 / 51 / 75 | 10 / 43 / 80 | 1 / 5 / 10 | 10 / 14 / 20 | 25 / 25 / 25 | 320 / 350 / 384 | 20 / 21 / 24 |
| 80 Phiêu Tuyết Xuyên Vân | - | 15-25 / 138-209 / 275-415 | 1 / 5 / 10 | - | 10 / 10 / 10 | 320 / 350 / 384 | 20 / 21 / 24 |
| 385 Thôi Song Vọng Nguyệt | 40 / 103 / 175 | 10 / 62 / 120 | 5 / 16 / 30 | 10 / 19 / 30 | 20 / 20 / 20 | 384 / 414 / 448 | 24 / 25 / 28 |
| 82 Tứ Tượng Đồng Quy | - | 35-45 / 167-236 / 315-450 | 5 / 16 / 30 | - | 25 / 29 / 35 | 384 / 399 / 416 | đứng yên |
| 88 Bất Diệt Bất Tuyệt | 80 / 224 / 385 | 10 / 138 / 282 | 10 / 28 / 50 | 15 / 33 / 54 | 30 / 32 / 35 | 448 / 478 / 512 | 28 / 29 / 32 |
| 91 Phật Quang Phổ Chiếu | - | 70-80 / 409-651 / 787-1287 | 10 / 28 / 50 | - | 30 / 44 / 60 | 400 (bảng) | đứng yên |
| 328 Tam Nga Tề Tuyết | 10 / 67 / 237 | 10 / 57 / 111 | 20 / 20 / 60 | 10 / 30 / 54 | 35 / 35 / 35 | 448 / 478 / 512 | 28 / 29 / 32 |
| 380 Phong Sương Toái Ảnh | - | 20-30 / 232-267 / 770-1000 | 20 / 20 / 60 | - | 30 / 46 / 65 | 400 (bảng) | đứng yên |
| 243 con của 82 | - | 35-45 / 167-236 / 315-450 | 5 / 16 / 30 | - | 25 / 29 / 35 | 384 / 399 / 416 | 12 (bảng) |
| 329 Ngọc Tuyền Tẩy Trần, con của 328 | 30 / 85 / 148 | - | 20 / 38 / 60 | 10 / 14 / 20 | - | 400 (bảng) | đứng yên |
| 331 Kim Đỉnh Phật Quang, con của 380 | - | 10 / 204 / 420 | 20 / 38 / 60 | - | - | 400 (bảng) | 24 / 25 / 28 |

Vũ khí: 85, 88, 328, 385 cần kiếm (EqtLimit 0), các skill khác không giới hạn. IsUseAR = 0 cho mọi skill, nên không tung chính xác.

Cộng dồn ở cấp 20: 80 cho 380 (75%) và 91 (35%); 82 cho 331 (76%); 85 cho 328 (60%) và 88 (35%); 88 cho 328 (70%); 385 cho 329 (49%); 91 cho 380 (80%). Server đã áp dụng các dòng này.

## Hình dạng chiêu

| Skill | Mình (server) | BK với dữ liệu của mình |
|---|---|---|
| 85, 80, 385, 88 | Missile bay thật | Missile bay thẳng, một viên, chạm một mục tiêu rồi biến mất |
| 82 | **Trúng ngay. Mục tiêu 100%, tối đa 6 quái khác 75%** | Một vùng tại mục tiêu sau 5 frame, phạm vi 2. Mọi mục tiêu nhận 100%. Kèm 243 |
| 243 | **Không bao giờ tung** | 4 viên quanh mục tiêu, bán kính 90 px, bay thẳng, **luôn ở cấp 1** |
| 91 | **Trúng ngay, tâm ở mục tiêu. Mục tiêu 100%, quái khác 75%, tối đa 6** | Một vùng quanh **người đánh** sau 5 frame, phạm vi 4. Mọi mục tiêu nhận 100% |
| 328 | 3 kiếm bay thật | 3 kiếm hàng ngang, cách nhau 32 px, xuyên qua mục tiêu. Kèm 329 từ cấp 11 |
| 329 | **Không bao giờ tung** | Một vùng quanh người đánh sau 3 frame, phạm vi 3 |
| 380 | **Trúng ngay. Mục tiêu 100%, quái khác 75%, tối đa 6** | Một vùng tại mục tiêu, phạm vi 3. Mọi mục tiêu nhận 100%. Kèm 331 từ cấp 11 |
| 331 | **Không bao giờ tung** | Missile xuất phát quanh người đánh (bán kính 34 px) và đuổi mục tiêu. Cấp 1-14: 1 viên, 15-19: 2, cấp 20: 3 |

Skill con được tung **ngay khi ra chiêu**, không đợi trúng đòn. Người đánh và mục tiêu giữ nguyên. Skill con tính sát thương riêng. 329 và 331 dùng cấp của skill cha.

## Bị động, vòng sáng và hồi máu

| Skill | Dữ liệu (cấp 1 / 10 / 20) | Mình | BK |
|---|---|---|---|
| 77 Nga Mi Kiếm pháp | Vật lý +15 / 109 / 215%, chí mạng +6 / 20 / 36% | Đúng dữ liệu, **cộng thêm 3% sát thương và 10 chính xác mỗi cấp** | Chỉ như dữ liệu, chỉ áp dụng khi cầm kiếm |
| 79 Nga Mi Chưởng pháp | Băng nội công +15 / 251 / 515 | Đúng dữ liệu, **cộng thêm 3% sát thương và 10 chính xác mỗi cấp** | Chỉ như dữ liệu |
| 252 Phật Pháp Vô Biên | Băng nội công +30 / 118 / 216 (cấp 30: 315). Băng ngoại công +70 / 146 / 230 (315). Tốc độ đánh và ra chiêu +12 / 28 / 46 (65). `coldenhance_p` 8 / 17 / 27 (37) | Có hai dòng băng. **Thiếu tốc độ và `coldenhance_p`. Cộng thêm 15 máu, 10 mana, 1/2 kháng mỗi cấp** | Như dữ liệu. `coldenhance_p` cộng thẳng vào số frame làm chậm |
| 93 Từ Hàng Phổ Độ | `lifereplenish_v` 275 / 500 / 750 trong 36 frame. Mana 100 | **Hồi ngay 21 / 30 / 40% máu tối đa, chỉ cho bản thân. Mana 6 / 9 / 12** | Hồi 275 / 500 / 750 mỗi 10 frame, tức 3-4 lần. Tác dụng cho bản thân và đồng minh quanh mục tiêu, phạm vi 5 |
| 86 Lưu Thủy | Tốc độ chạy +9 / 36 / 66% | Đúng dữ liệu, **cộng thêm 2% mỗi cấp cho người học, kể cả khi không bật** | Như dữ liệu, phạm vi 10 |
| 89 Mộng Điệp | Máu 1 / 7 / 15, mana 1 / 5 / 10 mỗi nhịp | Đúng số | Như dữ liệu, phạm vi 10 |
| 92 Phật Tâm Từ Hữu | Máu tối đa +30 / 75 / 125%, 144 frame | Đúng dữ liệu, **cộng thêm 15 máu, 10 mana, 1/2 kháng mỗi cấp** | Như dữ liệu, phạm vi 10 |
| 282 Thanh Âm Phạn Xướng | Hồi phục +1 / 10 / 20. Giảm thời gian chậm, độc, choáng 1 / 14 / 30%. `fatallystrikeres_p` 1 / 10 / 20 | **Thiếu `fatallystrikeres_p`** | Như dữ liệu, phạm vi 10 |
| 332 Phổ Độ Chúng Sinh | Máu 1 / 7 / 15, mana 1 / 5 / 10, mọi kháng 1 / 19 / 40% | Đúng số | Như dữ liệu, phạm vi 14 |

Nhịp vòng sáng là 10 frame ở cả hai bên.

## Hoàn thành khi

- [ ] Mọi task con đã `done`.
- [ ] Sát thương, mana, tầm đánh, vùng trúng và skill con khớp cột BK ở cấp 1, 10, 20.
- [ ] `cargo test -p gameserver` đạt.

## Ngoài phạm vi

Skill 712, 1061, 1062, 1091, 1114 và mọi skill sau SHXT.
