Evidence nghiệm thu #131 — kiểm thử hoàn chỉnh (2026-12-25)

Môi trường
- Goddess/Bishop/GameServer chạy local với RoleDB riêng.
- Nhân vật: CuiYan131, Thúy Yên, cấp 90, map 195 Nhạn Đãng Sơn.
- Map 195 là map dã ngoại, không có safe zone; fight_state=1.
- Vũ khí slot 2: Tê Hoàng Phụng Nghi Đao, detail=0, particular=1, series=2. Đây là đúng mã vũ khí đao Thúy Yên; client log xác nhận dmg=146..206 và weapon series.
- Runtime server settings được đồng bộ ReqLevel=80 cho skill 336, 337, 338.

Kết quả tự động
- cargo test --locked --workspace: đạt; log jx131-suite.log.
- cargo test --locked -p gameserver: 321 passed, 0 failed; log jx131-gameserver.log.
- cargo test --locked -p client: 296 passed, 0 failed; log jx131-client.log.
- scripts.test_sync_thuy_yen: 2 passed; log sync-test.log.
- test lưới đạn skill 105 và child skill 382/338: 1 passed; log targeted-missiles.log.
- test addphysicsmagic_v chỉ cộng khi có physics damage: 1 passed; log targeted-physics.log.

Kiểm thử cast qua GameServer
- Phiên đầu có thể hiện fail too_fast do cast liên tiếp; không dùng làm kết quả cuối.
- Phiên cuối có delay 2 giây giữa từng skill, đúng vũ khí, map ngoài safe zone:
  99, 102, 95, 97, 269, 105, 113, 100, 109, 108, 114, 111, 336, 337, 338 — tất cả đều `ok cast`.
- Log kết quả cuối: cuiyan-cast-equipped-delayed.log.
- Log phiên client có trang bị và fight_state=1: client-equipped.log.

Ảnh
- cuiyan-equipped.png: client native đăng nhập bằng nhân vật đã trang bị đao, ở map 195.
- cuiyan-equipped-skill-panel.png: cửa sổ kỹ năng client.
- cuiyan-client-105.png, cuiyan-client-111.png, cuiyan-client-269.png, cuiyan-client-336.png, cuiyan-client-337.png, cuiyan-client-338.png: ảnh client sau khi gán phím nhanh và kích hoạt các kỹ năng tiêu biểu.
- cuiyan-skills.png, cuiyan-skill-panel.png, cuiyan-hud.png: ảnh phiên trước, giữ lại để đối chiếu.

Lưu ý
- Toàn bộ log mô tả và ảnh nằm chung thư mục `.run/issue-131-evidence/`. Thư mục `.run/` bị gitignore nên evidence là artifact local, không nằm trong commit.
