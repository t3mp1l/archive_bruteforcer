"""Создаёт тестовые архивы с паролями для проверки bruteforcer."""
import os
import io
import pyzipper
import py7zr
import random
import string

BASE = r"e:\python\z_6\test_data"
ARCHIVES = os.path.join(BASE, "archives")
OUTPUT   = os.path.join(BASE, "output")
PASSWORDS_FILE = os.path.join(BASE, "passwords.txt")

os.makedirs(ARCHIVES, exist_ok=True)
os.makedirs(OUTPUT, exist_ok=True)

# ─── Генерируем файлы-наполнители ─────────────────────────────────────────────
def make_content(name: str, size_kb: int) -> bytes:
    """Генерирует текстовый контент заданного размера."""
    line = f"File: {name} | " + ("A" * 60) + "\n"
    data = (line * ((size_kb * 1024) // len(line) + 1)).encode()
    return data[:size_kb * 1024]

# ─── Список паролей ────────────────────────────────────────────────────────────
# Правильные пароли спрятаны на разных позициях в списке
CORRECT_PASSWORDS = {
    "archive_zip_1.zip": "secret123",
    "archive_zip_2.zip": "P@ssw0rd!",
    "archive_zip_3.zip": "qwerty777",
    "archive_7z_1.7z":   "dragon99",
    "archive_7z_2.7z":   "MyPass2024",
}

# Генерируем список ~500 фейковых паролей + правильные в случайных позициях
random.seed(42)
fake_passwords = []
for _ in range(490):
    length = random.randint(6, 12)
    chars = string.ascii_letters + string.digits
    fake_passwords.append(''.join(random.choices(chars, k=length)))

# Вставляем правильные пароли в список на разных позициях
all_passwords = fake_passwords[:]
insert_positions = sorted(random.sample(range(len(all_passwords) + 5), 5))
for i, pos in enumerate(insert_positions):
    all_passwords.insert(pos, list(CORRECT_PASSWORDS.values())[i])

with open(PASSWORDS_FILE, "w") as f:
    f.write("\n".join(all_passwords))

print(f"[+] Создан файл паролей: {len(all_passwords)} паролей")
for name, pwd in CORRECT_PASSWORDS.items():
    idx = all_passwords.index(pwd)
    print(f"    {name}: '{pwd}' — позиция №{idx+1}")

# ─── ZIP архивы ───────────────────────────────────────────────────────────────
# archive_zip_1.zip — 3 файла, ~100 KB каждый
with pyzipper.AESZipFile(
    os.path.join(ARCHIVES, "archive_zip_1.zip"), "w",
    compression=pyzipper.ZIP_DEFLATED, encryption=pyzipper.WZ_AES
) as zf:
    zf.setpassword(CORRECT_PASSWORDS["archive_zip_1.zip"].encode())
    for i in range(1, 4):
        zf.writestr(f"file_{i}.txt", make_content(f"zip1_file_{i}", 100))
print("[+] archive_zip_1.zip создан (3 файла x 100 KB, пароль: secret123)")

# archive_zip_2.zip — 5 файлов + подпапка, ~50 KB
with pyzipper.AESZipFile(
    os.path.join(ARCHIVES, "archive_zip_2.zip"), "w",
    compression=pyzipper.ZIP_DEFLATED, encryption=pyzipper.WZ_AES
) as zf:
    zf.setpassword(CORRECT_PASSWORDS["archive_zip_2.zip"].encode())
    for i in range(1, 6):
        zf.writestr(f"docs/document_{i}.txt", make_content(f"zip2_doc_{i}", 50))
    zf.writestr("readme.txt", b"Test archive for bruteforcer\n" * 100)
print("[+] archive_zip_2.zip создан (5 файлов + subdir, пароль: P@ssw0rd!)")

# archive_zip_3.zip — 1 большой файл ~500 KB
with pyzipper.AESZipFile(
    os.path.join(ARCHIVES, "archive_zip_3.zip"), "w",
    compression=pyzipper.ZIP_DEFLATED, encryption=pyzipper.WZ_AES
) as zf:
    zf.setpassword(CORRECT_PASSWORDS["archive_zip_3.zip"].encode())
    zf.writestr("bigfile.bin", make_content("bigfile", 500))
print("[+] archive_zip_3.zip создан (1 файл x 500 KB, пароль: qwerty777)")

# ─── 7z архивы ────────────────────────────────────────────────────────────────
# archive_7z_1.7z — 4 файла ~80 KB
with py7zr.SevenZipFile(
    os.path.join(ARCHIVES, "archive_7z_1.7z"), "w",
    password=CORRECT_PASSWORDS["archive_7z_1.7z"]
) as szf:
    for i in range(1, 5):
        data = make_content(f"7z1_file_{i}", 80)
        szf.writestr(data, f"data/file_{i}.dat")
print("[+] archive_7z_1.7z создан (4 файла x 80 KB, пароль: dragon99)")

# archive_7z_2.7z — 2 файла ~200 KB
with py7zr.SevenZipFile(
    os.path.join(ARCHIVES, "archive_7z_2.7z"), "w",
    password=CORRECT_PASSWORDS["archive_7z_2.7z"]
) as szf:
    for i in range(1, 3):
        data = make_content(f"7z2_file_{i}", 200)
        szf.writestr(data, f"report_{i}.txt")
print("[+] archive_7z_2.7z создан (2 файла x 200 KB, пароль: MyPass2024)")

print()
print("=" * 60)
print(f"Папка архивов:  {ARCHIVES}")
print(f"Папка вывода:   {OUTPUT}")
print(f"Файл паролей:   {PASSWORDS_FILE}")
print(f"Всего архивов:  5 (3 x ZIP, 2 x 7z)")
print(f"Всего паролей:  {len(all_passwords)}")
