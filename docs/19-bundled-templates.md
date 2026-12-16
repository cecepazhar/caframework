# Template halaman bawaan

CAFramework membawa sembilan halaman contoh. Semuanya berisi **data tiruan** dan tidak memanggil backend, jadi aman dijadikan titik awal. Di aplikasi hasil generate, halaman ini muncul di sidebar lewat `[[menus]]` di `app.toml`.

| Menu | Rute | Isi | Komponen CAUI utama |
|---|---|---|---|
| Dashboard | `/dashboard` | Ringkasan KPI, grafik, status | `TelemetryCard`, `ProgressBar`, `Table` |
| Table | `/table` | Tabel dengan cari, urut, paginasi | `SearchInput`, `Pagination`, `Select` |
| Form | `/form` | Formulir multi-langkah dan validasi | `Stepper`, `RangeSlider`, `PinInput`, `FileUpload` |
| Cards | `/cards` | Galeri kartu dan lencana | `Avatar`, `HoverCard`, `TotpBadge` |
| Analytics | `/analytics` | Grafik batang, lingkaran, skeleton | `ProgressBar`, `CircularProgress`, `Skeleton` |
| Landing | `/landing` | Halaman pemasaran (hero, harga, FAQ) | `Accordion`, `goto` |
| Blog | `/blog` | Daftar dan artikel unggulan | `Card`, `Breadcrumb`, `Kbd` |
| Changelog | `/changelog` | Riwayat rilis | `Breadcrumb`, tautan eksternal |
| Docs | `/docs` | Halaman dokumentasi dengan tab dan FAQ | `Tabs`, `Accordion` |

Selain itu ada **Notes** (contoh fitur penuh dengan database terenkripsi) dan **Settings** (pengaturan, AI, keamanan).

## Dokumentasi di dalam repositori

Panduan teknis ada di folder `docs/` dan diindeks di [`README.md`](README.md). Halaman `/docs` di aplikasi adalah template tampilan dokumentasi, bukan salinan folder ini.

## Memilih template untuk produk Anda

Template adalah entri `[[menus]]` biasa. Untuk produk turunan:

1. Hapus blok `[[menus]]` template yang tidak dipakai di `app.toml`.
2. Hapus izin `<key>:view` yang sesuai dari `[[rbac.roles]]`.
3. Jalankan `cargo run -p caf-xtask -- codegen`.
4. Hapus folder rute di `frontend/src/routes/<key>/` jika halamannya tidak dipakai lagi.

Izin tiap template bernama `<key>:view` (misalnya `dashboard:view`). Peran `super_admin` memiliki semuanya lewat `*`. Peran lain harus mendaftarkannya, seperti yang dilakukan `app.toml` bawaan.

## Sesi lokal dan menu

Menu hanya tampil untuk izin yang dimiliki sesi aktif. Setelah vault terbuka, aplikasi memanggil `ensure_session`: pada first run ia membuat profil lokal `Owner` berperan `super_admin`, dan seterusnya memakai profil tanpa PIN yang sudah ada. Profil yang semuanya ber-PIN tidak dibuka otomatis (alur PIN di UI belum ada; lihat `STATUS.md`).
