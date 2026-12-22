# Quản lý task

Mỗi task là một file `tasks/<id>-<slug>.md`. Không có file danh sách chung, để các PR song song không xung đột.

- `<id>`: 4 ký tự ngẫu nhiên `a-z0-9`.
- `<slug>`: 2-6 từ, chữ thường không dấu, nối bằng `-`.
- Tên file không đổi sau khi đã lên `main`.
- Tên nhánh = `task/` + tên file bỏ `.md`.

Các lệnh bên dưới chạy trong bash. Trên Windows dùng Git Bash.

## Tìm task sẵn sàng

```bash
git fetch origin --prune
git grep -E '^(status|type|priority|parent|deps):' origin/main -- 'tasks/*-*.md'
git ls-remote --heads origin 'task/*'
gh pr list --state open --limit 200 --json number,headRefName
```

Task **sẵn sàng** khi đủ cả bốn điều kiện:

1. `status` là `open` trên `origin/main`.
2. Mọi ID trong `deps` có `status: done` trên `origin/main`.
3. Không có nhánh nào trên `origin` và không có PR đang mở nào tên `task/<id>-<slug>`.
4. `type` là `task`, hoặc là `epic` chưa có file nào ghi nó ở `parent`.

Chọn `priority` nhỏ nhất trước. Nếu bằng nhau, chọn task bất kỳ.

Epic chưa có task con là việc lập kế hoạch. Nhận nó như một task: PR của nó chỉ thêm các file task con và cập nhật file epic, không sửa code game. Epic vẫn `open`, và `owner` để trống lại trong PR đó.

## Nhận task

```bash
git switch -c task/<id>-<slug> origin/main
# sửa "owner: <tài khoản GitHub>" trong tasks/<id>-<slug>.md
git commit -am "chore(task): nhận <id>"
git push -u origin HEAD
```

- **Phải commit trước khi push.** Nếu hai người cùng push một nhánh mới chưa có commit, git chấp nhận cả hai và không ai biết bị trùng.
- Push bị từ chối nghĩa là người khác đã nhận. Xóa nhánh local và chọn task khác. Không bao giờ force push.
- Không có quyền ghi vào repo: push lên fork rồi mở draft PR ngay. Draft PR là dấu hiệu đã nhận. Nếu có hai draft PR cho cùng một task, PR số nhỏ hơn được giữ.
- Không sửa file task mà người khác đang nhận.

## Hoàn thành

1. Tick các mục trong `## Hoàn thành khi` đã thật sự kiểm tra.
2. Đặt `status: done` trong cùng PR với code.
3. Tạo PR bằng `gh pr create`, có ID trong tiêu đề, ví dụ `fix(skill): ... (k7m2)`.
4. Xóa nhánh trên remote sau khi merge.

Nếu có mục không đạt được, giữ `status: open`, ghi lý do vào file task và báo cho người dùng.

Khi mọi task con của một epic đã `done`, người nhìn thấy đầu tiên kiểm tra các điều kiện của epic, rồi đặt epic thành `done` qua PR.

## Trả lại task

- Người nhận xóa nhánh trên remote, hoặc đóng draft PR.
- Nhánh không có commit mới trong 14 ngày là bị bỏ quên. Agent báo cho người dùng, không tự nhận lại. Chỉ người nhận hoặc chủ repo được xóa nhánh.

## Tạo task

```bash
LC_ALL=C tr -dc 'a-z0-9' </dev/urandom | head -c 4; echo     # ID mới
git ls-tree --name-only origin/main tasks/ | grep '/<id>-'   # không được in ra gì
git grep -il '<từ khóa>' origin/main -- 'tasks/*-*.md'       # tìm task trùng
```

Chép mẫu bên dưới, commit, rồi mở PR từ nhánh `chore/tao-task-<id>`. Không dùng tên `task/...` cho nhánh này, vì tên đó là dấu hiệu đã nhận task. Ai cũng tạo được task. Task mới tìm thấy khi đang làm việc khác có thể nằm chung PR đó. Người khác chỉ thấy task sau khi PR merge.

- Một task vừa một PR. Việc vừa một PR không cần epic: ghi kế hoạch ngay trong file task. Việc lớn hơn thì chia thành nhiều task dưới một epic.
- File task phải đủ để bắt đầu làm: không nhắc tới file trên máy cá nhân, đoạn chat hay đường dẫn local. Thiết kế dùng chung đặt ở epic, và task ghi rõ epic đó.
- Không ghi thông tin cá nhân. Repo này công khai.

### Mẫu

```markdown
---
status: open
type: task
priority: 2
parent:
deps: []
owner:
---

# [Khu vực] Tên task

## Bối cảnh

Lý do cần làm và hiện trạng.

## Việc cần làm

Thiết kế đầy đủ: quy tắc, công thức, bảng giá trị, vị trí trong mã, địa chỉ hàm gốc.

## Hoàn thành khi

- [ ] Điều kiện kiểm tra được.

## Ngoài phạm vi

Những gì không làm ở task này.
```

### Các trường

Mỗi trường nằm trên một dòng, để `git grep` đọc được.

| Trường | Giá trị | Quy tắc |
|---|---|---|
| `status` | `open`, `blocked`, `done` | `blocked` chỉ dùng khi bị chặn bởi việc ngoài `tasks/`. Ghi nguyên nhân ở `## Bối cảnh`. |
| `type` | `task`, `epic` | Epic gom các task và giữ thiết kế dùng chung. |
| `priority` | `1` đến `4` | `1`: chặn nhiều task khác hoặc làm hỏng game. `2`: mặc định. `3`: nên có. `4`: để sau. |
| `parent` | một ID, hoặc để trống | Epic chứa task này. |
| `deps` | `[]` hoặc `[k7m2, 9qhd]` | Các task phải `done` trước. Không được tạo vòng lặp. |
| `owner` | tài khoản GitHub, hoặc để trống | Chỉ ghi khi nhận task. |
| `github` | số issue | Chỉ có ở task chuyển từ GitHub issue. |
