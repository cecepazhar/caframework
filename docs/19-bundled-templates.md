# Template halaman bawaan

CAFramework membawa sembilan halaman contoh. Semuanya berisi **data tiruan** dan tidak memanggil backend, jadi aman dijadikan titik awal. Di aplikasi hasil generate, halaman ini muncul di sidebar lewat `[[menus]]` di `app.toml`.

Urutan blok `[[menus]]` di `app.toml` adalah urutan sidebar. Dashboard ada di urutan pertama dan menjadi `primary_action`, sehingga rute `/` langsung membuka Dashboard. Setiap menu memakai rute `/<key>`, termasuk Notes di `/notes`.

| Menu | Rute | Isi | Komponen CAUI utama |
|---|---|---|---|
| Dashboard | `/dashboard` | KPI, grafik pendapatan 12 bulan, target, pesanan terbaru, aktivitas | `StatCard`, `BarChart`, `ProgressBar`, `Table`, `Badge` |
| Table | `/table` | 48 pelanggan: cari, filter status/paket, urut, paginasi, detail, tambah dengan validasi | `SearchInput`, `Select`, `Table`, `Pagination`, `Modal` |
| Form | `/form` | Formulir tiga langkah dengan validasi dan langkah tinjau | `Stepper`, `Input`, `Select`, `Slider`, `RadioGroup`, `Switch` |
| Cards | `/cards` | Fitur, filter tab, kartu anggota tim | `Tabs`, `Avatar`, `AvatarGroup`, `Badge` |
| Analytics | `/analytics` | Rentang 7/30/90 hari, grafik, kanal, perangkat, halaman teratas | `SegmentedControl`, `StatCard`, `BarChart`, `ProgressBar` |
| Landing | `/landing` | Hero, fitur, harga, testimoni fiktif, FAQ, ajakan | `Accordion`, `Card`, `Button` |
| Blog | `/blog` | Kategori, cari, artikel unggulan, tampilan artikel, langganan | `Tabs`, `Breadcrumb`, `Card` |
| Changelog | `/changelog` | Linimasa rilis dengan filter jenis perubahan | `Tabs`, `Badge` |
| Docs | `/docs` | Mulai cepat dan indeks panduan `docs/` yang bisa dicari | `SearchInput`, `Card`, `Kbd` |

Setiap template punya pengalih **Preview state** (Data, Loading, Empty, Error) agar keempat keadaan halaman bisa dilihat tanpa backend. Pola ini ada di `frontend/src/lib/components/templates/` (`StateSwitch`, `StateView`). Semua teks memakai `t('tpl.…')` dari `frontend/src/lib/i18n/locales/templates.{en,id}.ts`.

Selain itu ada **Notes** (contoh fitur penuh dengan database terenkripsi) dan **Settings** (pengaturan, AI, keamanan).

## Warna dan tema

- `[app] accent` di `app.toml` dipasang sebagai `data-accent` pada `<html>` (`frontend/src/lib/accent.ts`). CAUI mengubahnya menjadi `--ca-brand`, jadi tombol utama, grafik, dan penanda menu mengikuti aksen produk.
- Shell memakai satu permukaan (`--ca-surface`). Halaman memakai `<PageContainer surface="none">` dan tidak melukis latar sendiri.
- Halaman dan komponen di `frontend/src` hanya boleh memakai token CAUI (`bg-[var(--ca-surface)]`, `text-[var(--ca-text-muted)]`, `bg-[var(--ca-brand)]`, dan seterusnya). Kelas palet tetap seperti `bg-sky-500` atau `bg-[#0e0e0e]` ditolak oleh guard `design_tokens` (`cargo run -p caf-xtask -- guard`). `text-white`/`bg-black` dengan opasitas masih boleh untuk lapisan di atas gambar atau latar gelap.

## Dokumentasi di dalam repositori

Panduan teknis ada di folder `docs/` dan diindeks di [`README.md`](README.md). Halaman `/docs` di aplikasi menampilkan indeks panduan ini; tiap kartu membuka berkasnya di repositori (`REPO_URL` dari `app.toml`). Daftar berkasnya ada di `frontend/src/routes/docs/guides.ts`, dan tesnya memastikan setiap berkas benar-benar ada.

## Memilih template untuk produk Anda

Template adalah entri `[[menus]]` biasa. Untuk produk turunan:

1. Hapus blok `[[menus]]` template yang tidak dipakai di `app.toml`.
2. Hapus izin `<key>:view` yang sesuai dari `[[rbac.roles]]`.
3. Jalankan `cargo run -p caf-xtask -- codegen`.
4. Hapus folder rute di `frontend/src/routes/<key>/` jika halamannya tidak dipakai lagi.

Izin tiap template bernama `<key>:view` (misalnya `dashboard:view`). Peran `super_admin` memiliki semuanya lewat `*`. Peran lain harus mendaftarkannya, seperti yang dilakukan `app.toml` bawaan.

## Sesi lokal dan menu

Menu hanya tampil untuk izin yang dimiliki sesi aktif. Setelah vault terbuka, aplikasi memanggil `ensure_session`: pada first run ia membuat profil lokal `Owner` berperan `super_admin`, dan seterusnya memakai profil tanpa PIN yang sudah ada. Profil yang semuanya ber-PIN tidak dibuka otomatis (alur PIN di UI belum ada; lihat `STATUS.md`).
