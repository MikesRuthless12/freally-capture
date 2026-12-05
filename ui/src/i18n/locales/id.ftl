# Freally Capture — id
#
# Fluent (.ftl). Keys must match en.ftl exactly; `npm run i18n:lint` fails the
# build on any missing or extra key. English is layered under every locale, so a
# key that slips through still renders in English rather than as a raw id.
#
# Do not reorder: keys are grouped as they appear in the UI.


# --- core ---
studio-mode = Mode Studio
toggle-on = aktif
toggle-off = nonaktif
stats = Statistik
core-ok = inti OK
hide-stats-dock = Sembunyikan dok statistik
show-stats-dock = Tampilkan dok statistik


# =============================================================
# --- shell ---
# =============================================================
# shell
# Extracted from ui/src/App.tsx, ui/src/panels/PreviewPanel.tsx,
# ui/src/panels/RemoteSessionBar.tsx.
# Reuses existing en.ftl keys (do NOT redefine here): studio-mode, toggle-on,
# toggle-off, stats, core-ok, hide-stats-dock, show-stats-dock.

# --- App shell (App.tsx) ---
app-save-error = Tidak dapat menyimpan pengaturan — perubahan tidak akan bertahan setelah restart.
studio-mode-leave = Keluar dari Mode Studio
studio-mode-enter-title = Mode Studio — edit scene pratinjau, lalu tayangkan ke program dengan transisi
vertical-canvas-title = Kanvas keluaran kedua (vertikal 9:16) — dapat direkam dan di-stream secara terpisah
app-version = v{ $version }
core-error = inti ERROR
core-unreachable = inti tidak dapat dijangkau (mode browser)
connecting-to-core = menghubungkan ke inti…
filters-source-fallback = Sumber

# --- Program preview (PreviewPanel.tsx) ---
preview-program-label = Pratinjau program
preview-program-output = Keluaran program
preview-canvas-editor = Editor kanvas
preview-px-to-edge-label = Piksel ke tepi bingkai
preview-px-to-edge = px ke tepi L { $left } · T { $top } · R { $right } · B { $bottom }
preview-program-heading = Program
preview-no-gpu = Tidak ditemukan adaptor GPU yang dapat digunakan — kompositor tidak dapat berjalan di mesin ini.
preview-starting-compositor = Memulai kompositor…
preview-empty-scene = Scene ini kosong — tambahkan sumber di panel Sumber, lalu geser, skalakan, dan putar langsung di kanvas ini.
preview-fps = { $fps } fps
preview-dropped = { $dropped } terjatuh

# --- Remote session bar (RemoteSessionBar.tsx) ---
remote-invite-received = Tautan undangan diterima
remote-join-with-webcam = Gabung dengan webcam
remote-dismiss = Tutup
remote-you-are-guest = Anda adalah tamu jarak jauh
remote-share-view-title = Bagikan layar Anda ke aplikasi tamu (mereka melihat tampilan Anda secara langsung)
remote-stop-sharing-view = Berhenti membagikan tampilan
remote-share-my-view = Bagikan tampilan saya
remote-allow-center-title = Izinkan tamu mengganti tampilan mana yang menempati bagian tengah (Anda tetap memegang kendali dan bisa mengembalikannya kapan saja)
remote-guest-switching = Peralihan oleh tamu:
remote-stop-screen = Hentikan layar
remote-share-screen = Bagikan layar
remote-share-screen-title-guest = Bagikan layar Anda dengan host (menjadi sumber yang bisa mereka jadikan tengah)
remote-center-request-label = Permintaan tampilan tengah
remote-center = Tengah
remote-center-my-cam = Kamera saya
remote-center-my-screen = Layar saya
remote-center-host-view = Tampilan host
remote-end-session = Akhiri sesi
remote-leave = Keluar
remote-host-view-heading = Tampilan host
remote-host-shared-view-label = Tampilan yang dibagikan host
remote-guest-position-label = Posisi tamu
remote-put-guest = Tempatkan tamu { $position }
remote-remove-title = Keluarkan tamu — mereka bisa bergabung lagi dengan tautan yang sama
remote-remove = Keluarkan
remote-ban-title = Blokir tamu — memblokir mereka dan membatalkan tautan undangan
remote-ban = Blokir
remote-guest-self-muted = tamu membisukan diri
remote-unmute-guest = Bunyikan tamu
remote-mute-guest = Bisukan tamu
remote-muted-by-host = Dibisukan oleh host
remote-unmute-mic = Bunyikan mik
remote-mute-mic = Bisukan mik
remote-waiting-for-host = menunggu host


# =============================================================
# --- sources-rail ---
# =============================================================
# sources-rail

# Generic fallbacks used where a source/video name is missing
sources-fallback-name = sumber
sources-fallback-video = video
sources-fallback-error = kesalahan
sources-kind-unknown = ?
sources-missing-source = (sumber hilang)

# Kind badges (small uppercase tag on each source row)
sources-badge-display = Layar
sources-badge-window = Jendela
sources-badge-portal = Portal
sources-badge-camera = Kamera
sources-badge-image = Gambar
sources-badge-media = Media
sources-badge-guest = Tamu
sources-badge-color = Warna
sources-badge-text = Teks
sources-badge-scene = Scene
sources-badge-slides = Slide
sources-badge-chat = Chat
sources-badge-audio-in = Audio Masuk
sources-badge-audio-out = Audio Keluar
sources-badge-app-audio = Audio Aplikasi
sources-badge-test-bars = Bar
sources-badge-test-grid = Kisi
sources-badge-test-sweep = Sapuan
sources-badge-test-tone = Nada
sources-badge-test-sync = Sinkron
sources-badge-timer = Timer

# Add-source menu items
sources-add-display = Tangkapan Layar
sources-add-window = Tangkapan Jendela
sources-add-game = Tangkapan Game (baca dulu)
sources-add-webcam = Perangkat Tangkapan Video
sources-add-image = Gambar
sources-add-media = Media (berkas video/gambar)
sources-add-remote-guest = Tamu Jarak Jauh (uji coba P2P)
sources-add-color = Warna
sources-add-text = Teks
sources-add-timer = Timer / Jam
sources-add-nested-scene = Scene Bersarang
sources-add-slideshow = Tayangan Gambar
sources-add-chat-overlay = Overlay Chat Langsung
sources-add-test-signal = Sinyal Uji
sources-add-audio-input = Tangkapan Input Audio
sources-add-audio-output = Tangkapan Output Audio
sources-add-app-audio = Audio Aplikasi (Windows)
sources-add-background-music = Musik Latar…
sources-background-music-note = Berulang, terdengar di pratinjau dan direkam/distream. Untuk memakai musik alih-alih suara video, bisukan strip Backdrop video di mixer.
sources-background-music-count = { $n } trek
sources-background-music-shuffle = Acak
sources-add-existing = Sumber yang ada…

# Panel header + toolbar buttons
sources-panel-title = Sumber
sources-group-title = Kelompokkan sumber — pilih dua item atau lebih, lalu Buat grup; item yang dikelompokkan bergerak dan tampil/sembunyi bersama
sources-group-aria = Kelompokkan sumber
sources-arrange = Susun: layar + sudut
sources-add-source = Tambah sumber

# Empty state
sources-empty = Tidak ada sumber di scene ini — tambahkan Tangkapan Layar, Jendela, Webcam, Gambar, Warna, atau Teks dengan “+”. Geser, skalakan, dan putar di kanvas; tombol di sisi kanan mengatur ulang urutan tumpukan.

# Per-row controls
sources-already-in-group = Sudah ada di { $name }
sources-pick-for-new-group = Pilih untuk grup baru
sources-pick-item-for-group = Pilih { $name } untuk grup baru
sources-hide = Sembunyikan
sources-show = Tampilkan
sources-hide-item = Sembunyikan { $name }
sources-show-item = Tampilkan { $name }
sources-stream-hide = Sembunyikan di stream
sources-stream-show = Tampilkan di stream
sources-stream-hide-item = Sembunyikan { $name } di stream
sources-stream-show-item = Tampilkan { $name } di stream
sources-record-hide = Sembunyikan di rekaman
sources-record-show = Tampilkan di rekaman
sources-record-hide-item = Sembunyikan { $name } di rekaman
sources-record-show-item = Tampilkan { $name } di rekaman
sources-unfocus-title = Batalkan fokus — pulihkan tata letak
sources-focus-title = Fokus — penuhi kanvas (Sorot Pembicara)
sources-unfocus-item = Batalkan fokus { $name }
sources-focus-item = Fokuskan { $name }
sources-center-title = Tengah — jadikan ini tampilan tengah bersama (kamera pindah ke rel)
sources-center-item = Jadikan tengah { $name }
sources-rename-item = Ganti nama { $name }
sources-in-group = Di grup { $name }

# Row status + retry
sources-retry-error = Coba lagi — { $message }
sources-retry-item = Coba lagi { $name }
sources-status-error = status: kesalahan
sources-open-privacy-title = Buka pengaturan privasi macOS untuk izin ini
sources-open-privacy-item = Buka pengaturan privasi untuk { $name }
sources-privacy-settings-button = pengaturan
sources-status-starting = memulai…
sources-status-live = langsung
sources-status-aria = status: { $state }

# Media row pause/resume
sources-media-resume-title = Lanjutkan video (langsung di stream)
sources-media-pause-title = Jeda video — tahan frame + bisukan, langsung di stream
sources-media-resume-item = Lanjutkan { $name }
sources-media-pause-item = Jeda { $name }

# Hover controls
sources-unlock = Buka kunci
sources-lock = Kunci
sources-unlock-item = Buka kunci { $name }
sources-lock-item = Kunci { $name }
sources-raise-title = Naikkan dalam tumpukan
sources-raise-item = Naikkan { $name }
sources-lower-title = Turunkan dalam tumpukan
sources-lower-item = Turunkan { $name }
sources-filters-title = Filter & campuran
sources-filters-item = Filter untuk { $name }
sources-properties-title = Properti
sources-properties-item = Properti dari { $name }
sources-remove-title = Hapus dari scene ini
sources-remove-item = Hapus { $name }

# Grouping footer
sources-create-group = Buat grup ({ $count })
sources-cancel = Batal

# Groups list
sources-groups-aria = Grup sumber
sources-hide-group = Sembunyikan grup
sources-show-group = Tampilkan grup
sources-item-count = · { $count } item
sources-ungroup-title = Pisahkan grup — item tetap di tempatnya
sources-ungroup-item = Pisahkan grup { $name }

# Live Chat Overlay picker
sources-chat-title = Tambah Overlay Chat Langsung
sources-chat-youtube-label = YouTube — URL channel, watch, atau live_chat (tanpa kunci, tanpa masuk)
sources-chat-youtube-placeholder = https://www.youtube.com/@yourchannel  ·  atau URL watch?v=
sources-chat-twitch-label = Twitch — nama channel (dibaca anonim, tanpa akun)
sources-chat-twitch-placeholder = yourchannel
sources-chat-kick-label = Kick — slug channel (endpoint publik, sebaik mungkin)
sources-chat-kick-placeholder = yourchannel
sources-chat-note = Pesan muncul dengan stempel waktu h:mm:ss AM/PM berjalan di latar transparan (default kanan atas; geser ke mana saja). Banjir chat hanya menua-keluarkan baris lama — tidak akan pernah menghentikan stream atau rekaman. Chat Facebook memerlukan token Graph Anda sendiri dan belum diimplementasikan — tidak pernah diperlukan dan tidak pernah menghalangi platform di atas.
sources-chat-add = Tambah overlay chat
sources-chat-default-name = Chat Langsung

# Image Slideshow picker
sources-slideshow-title = Tambah Tayangan Gambar
sources-slideshow-empty = Belum ada gambar — Telusuri menambahkannya secara berurutan.
sources-slideshow-remove-slide = Hapus slide { $number }
sources-slideshow-browse = Telusuri gambar…
sources-slideshow-per-slide-label = Per slide (ms)
sources-slideshow-crossfade-label = Crossfade (ms, 0 = potong)
sources-slideshow-loop-label = Loop (nonaktif = tahan slide terakhir)
sources-slideshow-shuffle-label = Acak tiap siklus
sources-slideshow-note = Crossfade memadukan gambar berukuran sama; ukuran berbeda dipotong tegas di batasnya (tanpa penskalaan diam-diam).
sources-slideshow-add = Tambah tayangan ({ $count })

# Nested Scene picker
sources-nested-title = Tambah Scene Bersarang
sources-nested-empty = Tidak ada scene lain untuk disarangkan — tambahkan scene kedua dulu.
sources-nested-scene-name = Scene: { $name }
sources-nested-note = Scene bersarang dirender langsung pada ukuran kanvas program dan mengikuti editannya sendiri; transformasi, filter, dan campuran berlaku padanya seperti sumber lain. Sumber audionya bergabung ke mix saat scene yang menampilkannya menjadi program.

# Display / Window capture picker
sources-capture-display-title = Tambah Tangkapan Layar
sources-capture-window-title = Tambah Tangkapan Jendela
sources-capture-looking = Mencari sumber…
sources-capture-none-displays = Tidak ada yang bisa ditangkap di sini — tidak ada layar yang ditemukan.
sources-capture-none-windows = Tidak ada yang bisa ditangkap di sini — tidak ada jendela yang ditemukan.
sources-capture-portal-note = Di Wayland, dialog sistem memilih layar atau jendela — aplikasi tidak bisa menangkap secara global di sana, jadi itulah jalur yang jujur (dan satu-satunya).
sources-capture-window-note = Pratinjau diperbarui langsung. Jendela yang diminimalkan menampilkan frame terakhirnya (atau tidak ada) sampai Anda memulihkannya.
sources-thumb-no-preview = tanpa pratinjau
sources-thumb-loading = memuat…

# Video Capture Device picker
sources-webcam-title = Tambah Perangkat Tangkapan Video
sources-webcam-looking = Mencari kamera…
sources-webcam-none = Tidak ada kamera atau kartu tangkap yang ditemukan.
sources-webcam-format-label = Format
sources-webcam-format-auto-loading = Otomatis (memuat format…)
sources-webcam-format-auto = Otomatis (resolusi tertinggi)
sources-webcam-card-presets-label = Preset kartu:
sources-webcam-preset-title = Pilih mode { $label } yang diiklankan kartu ini
sources-webcam-add = Tambah kamera

# Audio Input / Output capture picker
sources-audio-output-title = Tambah Tangkapan Output Audio
sources-audio-input-title = Tambah Tangkapan Input Audio
sources-audio-default-output = Output default (yang Anda dengar)
sources-audio-default-input = Input default
sources-audio-looking = Mencari perangkat audio…
sources-audio-none-output = Tidak ada perangkat tangkap audio desktop yang ditemukan di sini.
sources-audio-none-input = Tidak ada mikrofon atau line-in yang ditemukan.
sources-audio-input-note = Strip mixer mendapat meter VU, fader, bisukan, monitoring, filter (denoise, gate, kompresor…), dan penetapan track. Semuanya tetap di mesin ini.

# Application Audio picker
sources-appaudio-title = Tambah Audio Aplikasi
sources-appaudio-looking = Mencari aplikasi yang mengeluarkan suara…
sources-appaudio-none = Tidak ada aplikasi yang mengeluarkan suara saat ini — mulai pemutaran di aplikasi, lalu segarkan.
sources-appaudio-refresh = ⟳ Segarkan
sources-appaudio-note = Menangkap tepat audio aplikasi itu — VU, fader, bisukan, filter, dan track-nya sendiri.

# Game Capture picker
sources-game-title = Tangkapan Game
sources-game-checking = Memeriksa…
sources-game-use-portal = Gunakan Tangkapan Layar (Portal)
sources-game-use-window = Gunakan Tangkapan Jendela saja
sources-game-accept = Terima risiko & pilih game
sources-game-pick = Pilih jendela game untuk ditangkap. Tetap terkait hanya selama Anda memainkannya.

# Image picker
sources-image-title = Tambah Gambar
sources-image-file-label = Berkas gambar (PNG, JPEG, BMP, GIF, WebP…)
sources-image-add = Tambah gambar

# Path field
sources-browse = Telusuri…

# Media picker
sources-media-title = Tambah Media
sources-media-file-label = Berkas media (mp4, mkv, webm, mov, .frec, atau gambar)
sources-media-loop-label = Loop (mulai ulang dari awal saat selesai)
sources-media-note = .frec diputar melalui codec freally-video milik sendiri — tidak ada yang perlu diunduh. Format wire (mp4/mkv/webm/…) didekode melalui komponen FFmpeg sesuai-permintaan; audionya masuk ke mixer sebagai strip tersendiri.
sources-media-add = Tambah media

# Invite expiry options
sources-ttl-15min = 15 mnt
sources-ttl-30min = 30 mnt
sources-ttl-1hour = 1 jam
sources-ttl-1day = 1 hari

# Remote Guest form
sources-remote-copy-failed = tidak bisa menyalin — pilih tautan dan salin manual
sources-remote-join-failed = gagal bergabung: { $error }
sources-remote-title = Tamu Jarak Jauh (uji coba P2P)
sources-remote-host-heading = Host — undang tamu
sources-remote-start-hosting = Mulai jadi host
sources-remote-expires-label = Kedaluwarsa
sources-remote-invite-expiry-aria = Kedaluwarsa undangan
sources-remote-invite-link-aria = Tautan undangan
sources-remote-copied = Tersalin ✓
sources-remote-copy = Salin
sources-remote-share-note = Bagikan tautan ini (Discord / teks / email). Ia membawa sesi Anda dan kedaluwarsa sesuai pengaturan. Tamu membukanya dan bergabung dengan webcam mereka.
sources-remote-qr-note = Pindai di ponsel untuk bergabung langsung dari browser — kamera + mik, tanpa instalasi. Tautan freally:// yang bisa disalin di atas terbuka di Freally Capture pada mesin yang memilikinya.
sources-remote-guest-heading = Tamu — bergabung dengan undangan
sources-remote-paste-placeholder = tempel tautan undangan
sources-remote-invite-input-aria = Tautan undangan
sources-remote-join = Gabung dengan webcam
sources-remote-session-note = Kontrol sesi langsung (bisukan, akhiri) tetap ada di bilah di bagian atas jendela utama — Anda bisa menutup dialog ini.
sources-remote-stop-session = Hentikan sesi

# Invite QR
sources-invite-qr-aria = Kode QR tautan undangan

# Remote device pickers
sources-devices-output-unavailable = perutean output tidak tersedia — memutar di perangkat default
sources-devices-mic-test-failed = tes mik gagal: { $error }
sources-devices-heading = Perangkat audio sesi
sources-devices-microphone-label = Mikrofon
sources-devices-microphone-aria = Mikrofon sesi
sources-devices-system-default = Default sistem
sources-devices-output-label = Output
sources-devices-output-aria = Output audio sesi
sources-devices-stop-test = Hentikan tes
sources-devices-test = Tes — dengar diri sendiri
sources-devices-testing-note = bicara ke mik — Anda mendengar perangkat yang dipilih secara langsung
sources-devices-idle-note = mengulang mik Anda ke output (headphone menghindari feedback)

# TURN relay section
sources-turn-save-failed = tidak bisa menyimpan: { $error }
sources-turn-summary = Jaringan — relai TURN opsional (lanjutan)
sources-turn-note-1 = Sesi terhubung langsung (P2P) — gratis, tanpa perlu relai. Jika KEDUA sisi berada di balik NAT ketat, jalur langsung bisa gagal; relai TURN yang Anda jalankan sendiri lalu membawa medianya. Melewati ini tidak masalah — sebagian besar koneksi bekerja langsung saja.
sources-turn-note-2 = Opsi gratis: Oracle Cloud "Always Free" menjalankan coturn tanpa biaya (catatan: Oracle meminta kartu kredit saat mendaftar, tapi bentuk Always-Free tetap gratis). Langkah: 1) buat VM gratis, 2) pasang coturn, 3) buka UDP 3478, 4) atur user/kata sandi, 5) masukkan turn:ip-vm-anda:3478 + kredensialnya di sini. Kredensial Anda tetap di berkas pengaturan lokal dan tidak pernah dicatat.
sources-turn-url-label = URL TURN
sources-turn-url-placeholder = turn:host:3478 (kosong = langsung saja)
sources-turn-url-aria = URL TURN
sources-turn-username-label = Nama pengguna
sources-turn-username-aria = Nama pengguna TURN
sources-turn-credential-label = Kredensial
sources-turn-credential-aria = Kredensial TURN
sources-turn-note-3 = Relai aktif setelah ketiga bidang terisi (server TURN memerlukan kredensial) dan berlaku untuk sesi berikutnya yang Anda mulai atau ikuti. Verifikasi dengan panggilan tes relai-saja antara dua mesin Anda sendiri.
sources-turn-settings-unavailable = pengaturan tidak tersedia (mode browser)

# Color picker
sources-color-title = Tambah Warna
sources-color-label = Warna
sources-color-width-label = Lebar
sources-color-height-label = Tinggi
sources-color-add = Tambah warna
sources-testsignal-title = Tambahkan Sinyal Uji
sources-testsignal-pattern-label = Pola
sources-testsignal-bars = Bar warna SMPTE
sources-testsignal-grid = Kisi kalibrasi
sources-testsignal-sweep = Sapuan gerak
sources-testsignal-tone = Nada 1 kHz (−20 dBFS)
sources-testsignal-flash-beep = Kilat + bip sinkron A/V
sources-testsignal-note = Periksa adegan, encoder, proyektor, dan tujuan streaming tanpa kamera terpasang. Pola kilat + bip menggerakkan meja kalibrasi sinkron A/V.
sources-testsignal-add = Tambahkan sinyal uji
sources-timer-title = Tambahkan Timer
sources-timer-mode-label = Mode
sources-timer-wall-clock = Jam dinding
sources-timer-countdown = Hitung mundur
sources-timer-stopwatch = Stopwatch
sources-timer-since-live = Waktu sejak siaran
sources-timer-since-recording = Waktu sejak merekam
sources-timer-note = Durasi, format, gaya, dan aksi akhir hitung mundur ada di Properti sumber.
sources-timer-add = Tambahkan timer

# Text picker
sources-text-title = Tambah Teks
sources-text-label = Teks
sources-text-default = Teks
sources-text-color-label = Warna
sources-text-color-aria = Warna teks
sources-text-size-label = Ukuran (px)
sources-text-note = Keluarga font, perataan, pembungkusan, dan RTL ada di Properti sumber. Noto Sans bawaan (termasuk Arab/Ibrani) adalah default — identik di setiap mesin.
sources-text-add = Tambah teks

# Existing source picker
sources-existing-title = Tambah sumber yang ada
sources-existing-empty = Belum ada sumber — tambahkan satu ke scene mana pun dulu. Sumber yang ada bersifat berbagi: mengganti nama atau mengonfigurasi ulang satu memperbarui setiap scene yang menampilkannya.

# Screen + corners layout
sources-slot-off = Nonaktif
sources-slot-center = Tengah (layar)
sources-slot-top-left = Kiri Atas
sources-slot-top-right = Kanan Atas
sources-slot-bottom-left = Kiri Bawah
sources-slot-bottom-right = Kanan Bawah
sources-layout-title = Susun: Layar + sudut
sources-layout-empty = Tambahkan tangkapan layar dan satu atau lebih kamera ke scene ini dulu, lalu susun di sini.
sources-layout-note = Letakkan layar di tengah dan hingga empat kamera di sudut — tata letak penjelas / podcast Anda. Setiap sudut menampung webcam, jendela panggilan yang ditangkap, atau klip media. Anda bisa menggeser semuanya di kanvas setelahnya.
sources-layout-slot-aria = Slot untuk { $name }
sources-layout-apply = Terapkan tata letak


# =============================================================
# --- docks ---
# =============================================================
# docks
# Extracted from ui/src/panels/{ControlsDock,MixerDock,StatsDock,ScenesRail}.tsx
# The Stats panel title reuses the existing `stats` key (not redefined here).

# --- ControlsDock.tsx ---
controls-title = Kontrol
controls-start-stop-title-stop = Hentikan dan finalkan rekaman
controls-start-stop-title-start = Rekam feed program dengan konfigurasi Pengaturan → Output
controls-finalizing = ◌ Memfinalkan…
controls-stop-recording = ■ Hentikan Rekaman
controls-start-recording = ● Mulai Merekam
controls-marker-title = Jatuhkan penanda bab pada saat ini — masuk ke REKAMAN (bab mkv, atau berkas sidecar). Penanda stream di sisi platform memerlukan akun platform, yang aplikasi ini tidak pernah minta.
controls-marker = ◈ Penanda
controls-iso-lanes = Jalur ISO yang merekam di samping program: { $count }
controls-pause-title-resume = Lanjutkan — berkas berlanjut sebagai satu linimasa berkesinambungan
controls-pause-title-pause = Jeda — tidak ada frame yang ditulis; melanjutkan meneruskan berkas yang sama dan dapat diputar
controls-resume-recording = ▶ Lanjutkan Rekaman
controls-pause-recording = ⏸ Jeda Rekaman
controls-reactions-label = Reaksi (dipanggang ke dalam program)
controls-reactions-title = Apungkan reaksi di atas program — direkam DAN di-stream, jadi replay menampilkan momen persisnya. Penonton di chat juga memicunya (emoji reaksi mereka mengapung otomatis); banjir hanya membatasi yang ada di layar.
controls-react = Reaksi { $emoji }
controls-virtual-camera = ⌁ Mulai Kamera Virtual
controls-virtual-camera-stop = ⌁ Hentikan kamera virtual
controls-virtual-camera-ready = Terbitkan program sebagai kamera yang dapat dipilih aplikasi lain.
controls-saved = Tersimpan: { $path }

# --- MixerDock.tsx ---
mixer-title = Mixer Audio
mixer-monitor-error = monitor: { $error }
mixer-switch-to-horizontal = Beralih ke strip horizontal
mixer-switch-to-vertical = Beralih ke strip vertikal
mixer-layout-aria-vertical = Tata letak mixer: vertikal — beralih ke horizontal
mixer-layout-aria-horizontal = Tata letak mixer: horizontal — beralih ke vertikal
mixer-empty = Tidak ada sumber audio di scene ini — tambahkan Tangkapan Input Audio (mik) atau Tangkapan Output Audio (audio desktop) dengan “+” di Sumber. Strip mendapat meter VU, fader, bisukan, monitoring, filter, dan penetapan track.
mixer-advanced-title = Audio — { $name }
mixer-loudness-label = Loudness program (LUFS)
mixer-lufs = LUFS
mixer-momentary-title = Loudness sesaat (400 ms)
mixer-short-term-title = Loudness jangka pendek (3 s)
mixer-lufs-short = S { $value }
mixer-monitor-label = Monitor
mixer-monitor-device-aria = Perangkat output monitor
mixer-default-output = Output default
mixer-routing = Perutean
mixer-routing-title = Perutean output audio

# --- RoutingMatrixDialog.tsx (CAP-N30) ---
routing-title = Perutean audio
routing-intro = Tetapkan strip ke bus track, lalu kirim bus mana pun ke output fisik — feed untuk perekam hardware, speaker di ruangan lain, atau cue headphone di track cadangan. Monitor tetap memakai perangkatnya sendiri; rute ini ditambahkan di atasnya, jadi jika tidak ada yang diatur, mix tidak berubah.
routing-sends-title = Send ke track
routing-no-strips = Tidak ada sumber audio di scene ini.
routing-source = Sumber
routing-track = Track { $n }
routing-send-aria = Kirim { $source } ke track { $n }
routing-outputs-title = Output fisik
routing-master = Master
routing-off = Nonaktif
routing-default-output = Output default
routing-device-aria = Perangkat output untuk { $bus }
routing-trim-aria = Trim output untuk { $bus }
routing-trim-db = { $db } dB
routing-muted = Dibisukan
routing-device-error = Perangkat tidak tersedia

# --- DuckingMatrixDialog.tsx (CAP-N31) ---
mixer-ducking = Ducking
mixer-ducking-title = Matriks ducking
ducking-title = Matriks ducking
ducking-intro = Setiap sumber dapat men-duck sumber lainnya. Sebuah sel menurunkan target (kolom) setiap kali pemicu (baris) bersuara — pilih sel untuk mengatur kedalaman, ambang, dan pengaturan waktunya. Setiap pasangan adalah duck-nya sendiri, sehingga satu strip dapat di-duck oleh beberapa pemicu sekaligus.
ducking-need-two = Tambahkan minimal dua sumber audio untuk melakukan ducking di antaranya.
ducking-trigger-target = Pemicu ↓ / Target →
ducking-cell-aria = { $trigger } men-duck { $target }
ducking-pair = { $trigger } → { $target }
ducking-remove = Keluarkan
ducking-amount = Jumlah
ducking-threshold = Ambang
ducking-attack = Attack
ducking-release = Release
ducking-unit-db = dB
ducking-unit-ms = ms

# --- Loudness normalization (CAP-N34) ---
loudness-title = Normalisasi loudness
loudness-intro = Mengarahkan program secara perlahan menuju target loudness dengan batas puncak, agar streaming dan rekaman Anda berada pada level yang konsisten. Lambat dan lembut — mengarahkan, tidak pernah memompa.
loudness-enable = Arahkan program ke target
loudness-target = Target
loudness-target-option = { $target } LUFS
loudness-ceiling = Batas puncak (dBFS)
loudness-note = −14 LUFS cocok untuk pemutaran gaya YouTube; −16 adalah target streaming yang umum; −23 adalah siaran EBU R128. Target yang sama digunakan oleh tindakan Normalisasi pascarekam.
ltc-badge = LTC
ltc-title = Kode Waktu SMPTE (LTC)
ltc-intro = Hasilkan kode waktu linear SMPTE pada sebuah trek, dan baca LTC masuk dari input audio mana pun — kode waktu audio klasik untuk menyinkronkan perekam dan kamera eksternal saat pasca. Sepenuhnya luring.
ltc-generate = Hasilkan LTC ke sebuah trek
ltc-track = Trek kode waktu
ltc-track-option = Trek { $track }
ltc-fps = Laju bingkai
ltc-read = Baca LTC dari
ltc-read-off = Mati
ltc-decoded = Kode waktu masuk
ltc-no-lock = tidak ada sinyal
ltc-note = Generator menyinkron ke waktu hari, non-drop. Rekam treknya (tetapkan di pengaturan Output) atau arahkan ke output untuk memasok perangkat eksternal. Pembaca menggerakkan baris kode waktu overlay statistik dan mencap penanda bab.
loudness-on = LUFS { $target }
loudness-off = Norm. mati

# --- SoundboardDialog.tsx (CAP-N37) ---
mixer-soundboard = Soundboard
mixer-soundboard-title = Soundboard
soundboard-title = Soundboard
soundboard-add-pad = + Pad
soundboard-stop-all = Hentikan semua
soundboard-edit = Edit
soundboard-empty = Belum ada pad — tambahkan satu dan tetapkan klip audio lokal.
soundboard-new-pad = Pad baru
soundboard-no-clip = Tanpa klip
soundboard-audio-files = Berkas audio
soundboard-name = Nama
soundboard-choose-clip = Pilih klip…
soundboard-gain = Gain
soundboard-choke = Choke
soundboard-choke-none = Tidak ada
soundboard-loop = Ulangi
soundboard-auto-duck = Auto-ducking
soundboard-tracks = Track
soundboard-hotkey = Hotkey
soundboard-hotkey-placeholder = mis. Ctrl+Shift+1
soundboard-remove = Hapus

# --- PluginsDialog.tsx (CAP-N33) ---
mixer-plugins = Plugin
mixer-plugins-title = Plugin audio (CLAP / VST3)
plugins-title = Plugin audio
plugins-scanning = Memindai…
plugins-none = Tidak ada plugin CLAP atau VST3 yang ditemukan di folder standar.

# --- StatsDock.tsx (Panel title reuses `stats`) ---
stats-fps = FPS
stats-cpu = CPU
stats-memory = Memori
stats-dropped = Terjatuh
stats-render = Render
stats-gpu = GPU
stats-gpu-compositing = mengomposit
stats-gpu-idle = diam
stats-disk = Disk
stats-disk-free = tersedia
stats-disk-left = Sisa rekam
stats-disk-rate = ≈ { $rate } MB/s merekam
stats-vertical-fps = FPS 9:16
stats-targets-label = Target stream
stats-rehearsal-note = Gladi — target hanya memublikasikan ke sink lokal
stats-timeline-open = Linimasa
timeline-title = Linimasa sesi
timeline-empty = Belum ada rekaman — linimasa merekam selama streaming atau perekaman.
timeline-live = LIVE — masih merekam
timeline-fit = Paskan
timeline-legend-fps = fps
timeline-legend-behind = antrean encoder (frame tertinggal)
stats-shared-encode = · encode bersama
stats-starting = Memulai kompositor…

# --- ScenesRail.tsx ---
scenes-title = Scene
scenes-new-scene-name = Scene
scenes-add = Tambah scene
scenes-empty = Menghubungkan ke inti studio…
scenes-rename = Ganti nama { $name }
scenes-on-program = Di program
scenes-preview = Pratinjau { $name }
scenes-switch-to = Beralih ke { $name }
scenes-move-up = Naik
scenes-move-up-aria = Pindahkan { $name } ke atas
scenes-move-down = Turun
scenes-move-down-aria = Pindahkan { $name } ke bawah
scenes-last-stays = Scene terakhir tetap ada
scenes-remove = Hapus scene ini
scenes-remove-aria = Hapus { $name }
scenes-recent-title = Terbaru
scenes-recent-clear = Hapus
scenes-recent-clear-confirm = Hapus daftar scene terbaru?


# =============================================================
# --- components ---
# =============================================================
# components
# Extracted user-visible strings from ui/src/components/*.tsx:
#   ChannelStrip, LiveButton, RecDot, ReplayControls,
#   PropertiesDialog, AudioFiltersDialog, FiltersDialog, PickerShell.
# (Panel.tsx and NumberField.tsx render only caller-supplied props — no literals.)
# Brand names, technical tokens, and Fluent placeables are preserved verbatim.


# --- ChannelStrip.tsx ---
channelstrip-level = Level
channelstrip-monitor-off = Monitor nonaktif
channelstrip-monitor-only = Monitor saja (tidak dalam mix)
channelstrip-monitor-and-output = Monitor dan output
channelstrip-status-error = kesalahan
channelstrip-status-live = langsung
channelstrip-status-waiting-audio = menunggu audio
channelstrip-status = status: { $state }
channelstrip-status-waiting = menunggu
channelstrip-mute = Bisukan
channelstrip-unmute = Bunyikan
channelstrip-mute-source = Bisukan { $name }
channelstrip-unmute-source = Bunyikan { $name }
channelstrip-scene-mix-on = Mix per-scene AKTIF — strip ini menimpa mix global untuk scene ini (klik untuk mengikuti mix global lagi)
channelstrip-scene-mix-off = Mix per-scene — beri strip ini fader/bisukan sendiri untuk scene saat ini
channelstrip-scene-mix-label = Mix per-scene untuk { $name }
channelstrip-monitor-cycle = { $mode } — klik untuk berputar
channelstrip-monitor-mode = Mode monitor { $name }: { $mode }
channelstrip-audio-filters-title = Filter audio (denoise, gate, kompresor…)
channelstrip-audio-filters-label = Filter audio untuk { $name }
channelstrip-advanced-title = Offset sinkron & hotkey push-to-talk
channelstrip-advanced-label = Pengaturan audio lanjutan untuk { $name }
channelstrip-track-assignment = Penetapan track
channelstrip-track = Track { $n }
channelstrip-track-assigned = Track { $n } (ditetapkan)
channelstrip-track-label = Track { $n } untuk { $name }
channelstrip-device-error = kesalahan perangkat
channelstrip-audio-device-error = kesalahan perangkat audio
channelstrip-volume-label = Volume { $name } dalam desibel
channelstrip-ptt-hold = Push-to-talk: tahan { $key }
channelstrip-sync-offset = Offset sinkron (ms, 0–{ $max } — menunda audio ini)
channelstrip-solo-title = Solo (PFL) — monitor hanya mendengar strip yang di-solo; mix program tidak berubah
channelstrip-solo-source = Solo { $name } (PFL)
channelstrip-pan-label = Balance (klik dua kali untuk reset)
channelstrip-pan-aria = Balance { $name }
channelstrip-mono-label = Downmix ke mono
channelstrip-automix-label = Auto-mix (berbagi gain)
channelstrip-automix-note = Berbagi gain: mixer menjaga level gabungan semua strip auto-mix tetap stabil dan menyerahkannya kepada siapa pun yang sedang berbicara — ideal untuk panel multi-mik dan podcast. Mati sampai Anda menambahkan strip.
channelstrip-mix-minus-label = Mix-minus (N−1)
channelstrip-mix-minus-note = Menghasilkan return bebas gema untuk sumber ini — semua orang di program kecuali sumber ini sendiri. Gunakan untuk tamu jarak jauh agar mereka tidak mendengar suara mereka sendiri yang tertunda.
channelstrip-ptt-hotkey = Hotkey push-to-talk (senyap kecuali ditahan)
channelstrip-ptt-placeholder = mis. Ctrl+Shift+T atau F13
channelstrip-ptt-aria = Hotkey push-to-talk
channelstrip-ptm-hotkey = Hotkey push-to-mute (senyap saat ditahan)
channelstrip-ptm-placeholder = mis. Ctrl+Shift+M
channelstrip-ptm-aria = Hotkey push-to-mute
channelstrip-hotkeys-note = Hotkey bekerja saat aplikasi lain sedang fokus. Di Linux/Wayland, hotkey global mungkin tidak tersedia — itu batasan kompositor, dikatakan jujur.
channelstrip-apply = Terapkan


# --- LiveButton.tsx ---
livebutton-failure-ended = stream berakhir
livebutton-title-live = Akhiri stream — setiap target (rekaman yang berjalan tetap lanjut)
livebutton-title-offline = Go live ke setiap target Pengaturan → Stream yang diaktifkan
livebutton-end-stream = ■ Akhiri Stream
livebutton-aria-reconnecting = Menyambung ulang
livebutton-aria-live = Langsung
livebutton-badge-retry = coba lagi { $n }
livebutton-badge-live = langsung
livebutton-go-live = ⦿ Go Live
livebutton-rehearse = Gladi bersih
livebutton-rehearse-record-confirm = Rekam juga gladi ini ke file video?
livebutton-rehearse-title = Jalankan seluruh acara ke sink lokal — tidak ada yang dikirim
livebutton-end-rehearsal = Akhiri gladi
livebutton-title-rehearsing = Gladi sedang berlangsung — tidak ada yang keluar dari mesin ini
livebutton-badge-rehearsal = GLADI
livebutton-aria-rehearsal = Sedang gladi
livebutton-rehearsal-banner = Gladi — tidak ada yang keluar dari mesin ini


# --- RecDot.tsx ---
recdot-paused-aria = Rekaman dijeda
recdot-recording-aria = Merekam
recdot-tracks-one = { $count } track audio direkam
recdot-tracks-other = { $count } track audio direkam
recdot-paused = dijeda


# --- ReplayControls.tsx ---
replaycontrols-saved = Replay tersimpan — { $name }
replaycontrols-failure-stopped = buffer berhenti
replaycontrols-title-disarm = Nonaktifkan replay buffer (membuang riwayat yang belum disimpan)
replaycontrols-title-arm = Aktifkan replay buffer bergulir — menyimpan N detik terakhir siap disimpan (encode ringannya sendiri; stream dan rekaman tak tersentuh)
replaycontrols-replay-seconds = ⟲ Replay { $seconds }s
replaycontrols-arm = ⟲ Aktifkan Replay Buffer
replaycontrols-save-title = Simpan N detik terakhir ke folder rekaman (juga di hotkey Simpan-Replay)
replaycontrols-save = ⤓ Simpan


# --- PropertiesDialog.tsx ---
properties-title = Properti — { $name }
properties-name = Nama
properties-cancel = Batal
properties-apply = Terapkan
properties-youtube = YouTube — URL channel / watch / live_chat (tanpa kunci, tanpa masuk, selamanya)
properties-twitch = Twitch — nama channel (anonim)
properties-kick = Kick — slug channel (endpoint publik)
properties-width-px = Lebar (px)
properties-lines = Baris
properties-font-px = Font (px)
properties-images = Berkas gambar (satu path per baris, ditampilkan berurutan)
properties-per-slide = Per slide (ms)
properties-crossfade = Crossfade (ms, 0 = potong)
properties-loop-slideshow = Loop (nonaktif = tahan slide terakhir)
properties-shuffle = Acak tiap siklus
properties-nested-scene = Scene yang disusun sumber ini (scene yang sudah memuat scene ini ditolak)
properties-portal-note = Portal ScreenCast Wayland memilih layar atau jendela di dialog sistem setiap kali sumber ini dimulai — tidak ada yang perlu dikonfigurasi di sini, memang begitu dirancang.
properties-appaudio-capturing = Menangkap audio dari { $exe }
properties-appaudio-exe-fallback = sebuah aplikasi
properties-appaudio-pid = · pid { $pid }
properties-appaudio-note = Tambahkan ulang sumber untuk menargetkan aplikasi berbeda (id proses berubah saat aplikasi dimulai ulang).
properties-image-file = Berkas gambar
properties-media-file = Berkas media (mp4, mkv, webm, mov, .frec, atau gambar)
properties-media-loop = Loop (mulai ulang dari awal saat selesai)
properties-media-hwdecode = Dekode perangkat keras (jatuh ke perangkat lunak sendiri)
properties-media-note = .frec diputar melalui codec freally-video milik sendiri — tidak ada yang perlu diunduh. Format video lain didekode melalui komponen FFmpeg sesuai-permintaan. Audio berkas mendapat strip mixer sendiri; offset sinkron strip menyetel halus penyelarasan A/V. Klip tanpa audio membiarkan stripnya senyap.
properties-color = Warna
properties-width = Lebar
properties-height = Tinggi
properties-testtone-note = Gelombang sinus 1 kHz terus-menerus pada −20 dBFS. Level dan bisu diatur di strip mixer-nya; tidak ada lagi yang perlu diatur.
properties-timer-format = Format waktu (strftime)
properties-timer-format-note = mis. %H:%M:%S (bawaan), %I:%M %p, %A %H:%M — pola tak valid kembali ke %H:%M:%S.
properties-timer-utc = Offset UTC (menit)
properties-timer-utc-placeholder = waktu lokal
properties-timer-duration = Durasi (detik)
properties-timer-clock = Hitung mundur ke waktu jam
properties-timer-end = Saat nol
properties-timer-end-none = Tidak ada
properties-timer-end-flash = Kedipkan timer
properties-timer-end-switch = Ganti adegan
properties-timer-end-scene = Adegan
properties-timer-size = Ukuran (px)
properties-timer-start = Mulai
properties-timer-pause = Jeda
properties-timer-reset = Reset
properties-text-file = Baca dari file (path; kosong = pakai teks di atas)
properties-text-binding = Uraikan sebagai
properties-text-binding-whole = Seluruh file
properties-text-binding-csv = Sel CSV
properties-text-binding-json = Pointer JSON
properties-text-csv-row = Baris
properties-text-csv-column = Kolom
properties-text-csv-column-placeholder = nama atau nomor
properties-text-json-pointer = Pointer
properties-text-file-note = File dibaca ulang dalam setengah detik setelah berubah. Penulisan atomik (temp + rename) ditoleransi: nilai baik terakhir tetap tampil selama pertukaran.
avsync-title = Kalibrasi Sinkron A/V
avsync-intro = Putar pola kilat + bip bawaan lewat layar dan speaker, tangkap kembali dengan kamera dan mikrofon yang ingin diselaraskan — meja kerja mengukur selisihnya. Lingkarannya melewati layar dan speaker, jadi latensi kecil keduanya ikut terhitung.
avsync-video-label = Kamera (sumber video)
avsync-audio-label = Mikrofon (sumber audio)
avsync-pick = Pilih sumber…
avsync-no-video = Tambahkan kamera sebagai sumber dulu — meja kerja mengukur sumber, bukan perangkat mentah.
avsync-no-audio = Tambahkan mikrofon sebagai sumber audio dulu.
avsync-projector = Tampilkan program layar penuh di
avsync-projector-open = Buka proyektor
avsync-projector-window-title = Program — sinkron A/V
avsync-start-note = Memulai menambahkan sumber "Pola Sinkron A/V" sementara di atas adegan aktif dan membunyikan bip di perangkat monitor. Semuanya dihapus saat selesai.
avsync-manual = Offset sinkron (ms, manual)
avsync-start = Mulai kalibrasi
avsync-measuring = Mengukur sekitar 12 detik — arahkan kamera ke program yang berkedip dan jaga ruangan tetap tenang…
avsync-flash-seen = Kamera melihat kilat
avsync-flash-waiting = Menunggu kamera melihat kilat…
avsync-beep-heard = Mikrofon mendengar bip
avsync-beep-waiting = Menunggu mikrofon mendengar bip…
avsync-cancel = Batal
avsync-result-offset = Video tiba { $offset } ms setelah audio.
avsync-result-detail = Diukur dari { $cycles } siklus, ±{ $jitter } ms.
avsync-negative = Audio sudah tiba lebih lambat dari video. Menunda audio tak bisa memperbaiki arah ini — jika strip lain membawa suara kamera ini, turunkan offset-nya di sana.
avsync-over-cap = Selisih terukur melampaui batas offset { $max } ms. Selisih sebesar itu biasanya berarti sumber yang salah — periksa rantainya lalu ukur ulang.
avsync-applied = Diterapkan — offset sinkron mikrofon kini { $offset } ms.
avsync-apply = Terapkan { $offset } ms ke mikrofon
avsync-again = Ukur ulang
avsync-close = Tutup
avsync-error-noFlash = Kamera tak pernah melihat kilat. Arahkan ke program yang berkedip (layar penuh membantu), pastikan sumbernya hidup, lalu ukur ulang.
avsync-error-noBeep = Mikrofon tak pernah mendengar bip. Pastikan perangkat monitor terdengar dan mikrofon hidup (tidak tertahan push-to-talk), lalu ukur ulang.
avsync-error-tooFewCycles = Siklus kilat/bip yang bersih tidak cukup. Jaga pola tetap jelas terlihat dan terdengar sepanjang pengukuran.
avsync-error-notThePattern = Yang terlihat/terdengar tidak berulang seirama pola — kemungkinan cahaya atau bising ruangan, bukan sinyal uji.
avsync-error-unstable = Antar siklus terlalu berbeda untuk satu angka. Stabilkan kamera, kurangi bising, lalu ukur ulang.
hotkey-audit-title = Peta Hotkey
hotkey-audit-search = Cari
hotkey-audit-filter = Fitur
hotkey-audit-filter-all = Semua fitur
hotkey-audit-col-key = Tombol
hotkey-audit-col-action = Aksi
hotkey-audit-col-where = Di mana
hotkey-audit-col-status = Status
hotkey-audit-ok = OK
hotkey-audit-shared = Dipakai bersama { $count } ikatan
hotkey-audit-unregistered = Tidak terdaftar di OS (dipakai aplikasi lain atau tak tersedia)
hotkey-audit-invalid = Bukan pintasan yang valid
hotkey-audit-empty = Belum ada hotkey — ikat di Pengaturan → Hotkey atau di strip mixer.
hotkey-audit-export = Ekspor contekan
hotkey-audit-exported = Disimpan ke { $path }
hotkey-audit-note = Ikat dan ubah tombol di Pengaturan → Hotkey (aksi global) dan di tiap strip mixer (push-to-talk / push-to-mute); tabel ini mengaudit dan mendokumentasikannya.
hotkey-audit-action-record = Alihkan rekaman
hotkey-audit-action-go-live = Alihkan siaran
hotkey-audit-action-transition = Jalankan transisi
hotkey-audit-action-save-replay = Simpan replay
hotkey-audit-action-add-marker = Tambah penanda
hotkey-audit-action-still = Ambil gambar diam
hotkey-audit-action-panic = Layar panik
hotkey-audit-action-timer-toggle = Mulai/jeda semua timer
hotkey-audit-action-timer-reset = Reset semua timer
hotkey-audit-action-ptt = Push-to-talk
hotkey-audit-action-ptm = Push-to-mute
hotkey-audit-feature-recording = Rekaman
hotkey-audit-feature-streaming = Siaran
hotkey-audit-feature-studio = Mode studio
hotkey-audit-feature-replay = Replay
hotkey-audit-feature-markers = Penanda
hotkey-audit-feature-stills = Gambar diam
hotkey-audit-feature-panic = Panik
hotkey-audit-feature-timers = Timer
hotkey-audit-feature-audio = Audio (per sumber)
properties-text = Teks
properties-font-family = Keluarga font (sistem; kosong = default)
properties-size-px = Ukuran (px)
properties-text-color = Warna teks
properties-align = Perataan
properties-align-left = kiri
properties-align-center = tengah
properties-align-right = kanan
properties-line-spacing = Spasi baris
properties-wrap-width = Lebar bungkus (px; 0 = nonaktif)
properties-force-rtl = Paksa kanan-ke-kiri
properties-text-note = Rendering memakai shaping sesungguhnya (penyambungan Arab, ligatur) dan pengurutan baris bidi. Keluarga Noto Sans bawaan (termasuk Arab/Ibrani) adalah default; keluarga sistem juga berfungsi. CJK memakai font sistem untuk saat ini.
properties-repick-capturing = Menangkap: { $label }
properties-repick-looking = Mencari sumber…
properties-repick-none-displays = Tidak ada layar yang ditemukan untuk dipilih ulang.
properties-repick-none-windows = Tidak ada jendela yang ditemukan untuk dipilih ulang.
properties-repick-again = Pilih lagi:
properties-device = Perangkat
properties-video-current-device = (perangkat saat ini)
properties-format = Format
properties-format-auto-loading = Otomatis (memuat format…)
properties-deinterlace = Deinterlacing
properties-deinterlace-off = Mati
properties-deinterlace-discard = Buang (gandakan baris satu field)
properties-deinterlace-bob = Bob (field bergantian)
properties-deinterlace-linear = Linear (interpolasi)
properties-deinterlace-blend = Campur (rata-rata field)
properties-deinterlace-adaptive = Adaptif gerak (kelas yadif)
properties-field-order = Urutan field
properties-field-order-top = Field atas dulu
properties-field-order-bottom = Field bawah dulu
properties-deinterlace-note = Untuk umpan kartu tangkap yang interlaced. CPU murni, sama di semua OS; mengubahnya memulai ulang perangkat (seperti ganti format).
camera-controls-title = Kontrol kamera
camera-controls-refresh = Segarkan
camera-controls-reset = Reset profil
camera-controls-empty = Belum ada kontrol — perangkat harus sedang streaming (tambahkan ke adegan dulu), dan sebagian backend tidak melaporkan apa pun (terutama macOS). Ini keadaan jujur per OS.
camera-controls-note = Perubahan berlaku langsung dan tersimpan ke profil perangkat, diterapkan ulang saat dicolok kembali dan saat mulai ulang.
camera-control-brightness = Kecerahan
camera-control-contrast = Kontras
camera-control-hue = Rona
camera-control-saturation = Saturasi
camera-control-sharpness = Ketajaman
camera-control-gamma = Gamma
camera-control-white-balance = White balance
camera-control-backlight = Kompensasi cahaya latar
camera-control-gain = Gain
camera-control-pan = Pan
camera-control-tilt = Tilt
camera-control-zoom = Zoom
camera-control-exposure = Eksposur
camera-control-iris = Iris
camera-control-focus = Fokus
properties-format-auto = Otomatis (resolusi tertinggi)
properties-audio-capture-of = Tangkap audio dari
properties-audio-default-output = Output default (yang Anda dengar)
properties-audio-default-input = Input default
properties-audio-default-suffix = (default)
properties-audio-current-device = (perangkat saat ini: { $id })


# --- AudioFiltersDialog.tsx ---
audiofilters-name-gain = Gain
audiofilters-name-noise-gate = Noise Gate
audiofilters-name-compressor = Kompresor
audiofilters-name-limiter = Limiter
audiofilters-name-eq = EQ 3-Band
audiofilters-name-denoise = Denoise
audiofilters-name-ducking = Ducking
audiofilters-name-parametric-eq = EQ Parametrik
audiofilters-name-de-esser = De-esser
audiofilters-name-rumble-guard = Rumble Guard
# --- Voice-chain presets (CAP-N39) ---
audiofilters-voice-preset = Preset
audiofilters-voice-preset-pick = Preset suara…
audiofilters-voice-broadcast = Suara siaran
audiofilters-voice-podcast = Suara podcast
audiofilters-voice-clean = Suara bersih
audiofilters-voice-none = Bersihkan rantai
# --- De-esser + rumble guard params (CAP-N36) ---
audiofilters-deesser-freq = Frekuensi sibilan (Hz)
audiofilters-deesser-amount = Reduksi maks (dB)
audiofilters-rumble-freq = Low-cut (Hz)
audiofilters-title = Filter audio — { $name }

# --- ParametricEqEditor.tsx (CAP-N35) ---
eq-graph-aria = Kurva respons EQ parametrik dengan spektrum langsung
eq-band-type = Tipe
eq-freq = Hz
eq-gain = dB
eq-q = Q
eq-add-band = + Band
eq-remove-band = Hapus band
eq-type-bell = Bell
eq-type-lowShelf = Low shelf
eq-type-highShelf = High shelf
eq-type-notch = Notch
eq-type-highPass = High-pass
eq-type-lowPass = Low-pass
audiofilters-chain-header = Rantai filter (atas jalan dulu, sebelum fader)
audiofilters-add = + Tambah filter
audiofilters-add-menu = Tambah filter audio
audiofilters-empty = Belum ada filter — denoise mik (DSP klasik, tanpa ML), gate ruangan, jinakkan puncak dengan kompresor, atau duck musik di bawah suara Anda.
audiofilters-enable = Aktifkan { $name }
audiofilters-run-earlier = Jalankan lebih awal
audiofilters-move-up = Pindahkan { $name } ke atas
audiofilters-run-later = Jalankan lebih akhir
audiofilters-move-down = Pindahkan { $name } ke bawah
audiofilters-remove-title = Hapus filter
audiofilters-remove = Hapus { $name }
audiofilters-gain-db = Gain (dB)
audiofilters-open-db = Buka pada (dB)
audiofilters-close-db = Tutup pada (dB)
audiofilters-attack-ms = Attack (ms)
audiofilters-hold-ms = Hold (ms)
audiofilters-release-ms = Release (ms)
audiofilters-ratio = Rasio (:1)
audiofilters-threshold-db = Ambang (dB)
audiofilters-output-gain-db = Gain output (dB)
audiofilters-ceiling-db = Ceiling (dB)
audiofilters-low-db = Low (dB)
audiofilters-mid-db = Mid (dB)
audiofilters-high-db = High (dB)
audiofilters-strength = Kekuatan
audiofilters-denoise-note = Penekanan spektral DSP-klasik milik sendiri — noise tetap (kipas, desis) turun sementara ucapan lolos. Tanpa ML, tanpa model, sesuai charter.
audiofilters-duck-under = Duck di bawah
audiofilters-ducking-trigger = Sumber pemicu ducking
audiofilters-pick-trigger = (pilih pemicu — mis. mik Anda)
audiofilters-trigger-at-db = Picu pada (dB)
audiofilters-duck-by-db = Duck sebesar (dB)


# --- FiltersDialog.tsx ---
filters-name-chroma-key = Chroma Key
filters-name-color-key = Color Key
filters-name-luma-key = Luma Key
filters-name-render-delay = Render Delay
filters-name-color-correction = Koreksi Warna
filters-name-lut = Terapkan LUT
filters-name-blur = Blur
filters-name-mask = Masker Gambar
filters-name-sharpen = Pertajam
filters-name-scroll = Gulir
filters-name-perspective = Perspektif
filters-name-fade-loop = Lingkaran pudar
filters-name-crop = Pangkas
filters-title = Filter — { $name }
filters-blend-mode = Mode campuran
filters-chain-header = Rantai filter (atas jalan dulu)
filters-add = + Tambah filter
filters-add-menu = Tambah filter
filters-empty = Belum ada filter — chroma key webcam, koreksi warna tangkapan, atau gulir ticker.
filters-enable = Aktifkan { $name }
filters-run-earlier = Jalankan lebih awal
filters-move-up = Pindahkan { $name } ke atas
filters-run-later = Jalankan lebih akhir
filters-move-down = Pindahkan { $name } ke bawah
filters-remove-title = Hapus filter
filters-remove = Hapus { $name }
filters-key-color-rgb = Warna kunci (warna apa pun, jarak RGB)
filters-similarity = Kemiripan
filters-smoothness = Kehalusan
filters-luma-min = Luma min (kunci lebih gelap keluar)
filters-luma-max = Luma maks (kunci lebih terang keluar)
filters-delay = Delay (ms — hanya video, mis. untuk sinkron dengan audio; dibatasi 500)
filters-key-color = Warna kunci
filters-spill = Spill
filters-gamma = Gamma
filters-brightness = Kecerahan
filters-contrast = Kontras
filters-saturation = Saturasi
filters-hue-shift = Pergeseran hue
filters-opacity = Opasitas
filters-cube-file = Berkas .cube
filters-amount = Jumlah
filters-radius = Radius
filters-name-shader = Shader (WGSL)
filters-shader-gallery = Galeri
filters-shader-gallery-pick = Muat preset…
filters-shader-gallery-grayscale = Skala abu-abu
filters-shader-gallery-invert = Balikkan
filters-shader-gallery-scanlines = Garis pindai
filters-shader-gallery-vignette = Vinyet
filters-shader-source = Kode sumber shader (WGSL)
filters-shader-hint = Tulis effect(uv, color, p, texel, time) WGSL yang mengembalikan vec4. Anotasi parameter dengan // @param name min max default untuk slider. Shader yang tidak valid diabaikan — sumber ditampilkan tanpa filter sampai berhasil dikompilasi.
filters-name-bezier-mask = Masker Bézier
filters-mask-editor-hint = Seret titik untuk memindahkannya, klik dua kali untuk menambah, klik kanan titik untuk menghapusnya.
filters-mask-shape = Bentuk
filters-mask-shape-pick = Preset…
filters-mask-shape-rectangle = Persegi panjang
filters-mask-shape-diamond = Belah ketupat
filters-mask-shape-hexagon = Segi enam
filters-mask-shape-circle = Lingkaran
filters-mask-feather = Pelembutan tepi
filters-mask-export-wipe = Ekspor sebagai wipe…
filters-mask-image = Gambar masker
filters-mask-mode = Mode
filters-mask-alpha = alpha
filters-mask-luma = luma
filters-mask-invert = balik
filters-speed-x = Kecepatan X (px/s)
filters-speed-y = Kecepatan Y (px/s)
filters-tilt = Kemiringan
filters-far-fade = Pudar tepi jauh
filters-fade-in-s = Muncul (dtk)
filters-visible-s = Terlihat (dtk)
filters-fade-out-s = Memudar (dtk)
filters-hidden-s = Tersembunyi (dtk)
filters-crop-left = kiri
filters-crop-top = atas
filters-crop-right = kanan
filters-crop-bottom = bawah
filters-crop-aria = pangkas { $side }


# --- PickerShell.tsx ---
pickershell-refresh-aria = Segarkan
pickershell-refresh-title = Segarkan daftar
pickershell-close = Tutup


# =============================================================
# --- dialogs ---
# =============================================================
# dialogs
# Extracted user-visible strings from the dialog panels:
#   BugReport, Updates, Models, Recordings, OpenedFrec,
#   VerticalCanvasDialog, EulaGate.
# Brand names, technical tokens, and Fluent placeables are preserved verbatim.


# --- BugReport.tsx ---
bugreport-title = Laporkan bug
bugreport-intro = Laporan bersifat anonim dan opt-in — tidak ada yang dikirim otomatis. Anda akan meninjau teks persis di bawah, lalu mengirimkannya lewat isu GitHub yang sudah terisi atau aplikasi email Anda. Tanpa data pribadi (path home dan nama pengguna Anda disamarkan); tanpa akun, tanpa server.
bugreport-picture-ready = Gambar jendela ini ada di papan klip Anda. Setelah issue atau email terbuka, tekan Ctrl+V (Cmd+V di Mac) di teksnya untuk menambahkannya.
bugreport-crash-notice = Freally Capture tertutup tak terduga pada jalannya sebelumnya — detail crash anonim disertakan di bawah. Melaporkannya membantu memperbaikinya cepat.
bugreport-description-label = Apa yang sedang Anda lakukan saat itu terjadi? (opsional)
bugreport-description-placeholder = mis. pratinjau membeku saat saya menambah webcam kedua
bugreport-include-crash = Sertakan detail crash anonim dari jalannya terakhir
bugreport-preview-label = Persis apa yang akan dikirim
bugreport-open-github = Buka isu GitHub
bugreport-gmail-title = Membuka jendela tulis Gmail di browser Anda, sudah terisi. Belum masuk? Google menampilkan layar login-nya dulu.
bugreport-compose-gmail = Tulis di Gmail
bugreport-email-title = Membuka draf di aplikasi email default PC ini (Outlook, Thunderbird, Mail…)
bugreport-send-email = Kirim email
bugreport-copied = Tersalin ✓
bugreport-copy-report = Salin laporan
bugreport-dismiss-crash = Abaikan crash
bugreport-copy-failed = tidak bisa menyalin — pilih teks dan salin manual
# Composed report preview rendered into the <pre> block
bugreport-preview-what-happened = APA YANG TERJADI
bugreport-preview-no-description = (tidak ada deskripsi diberikan)
bugreport-preview-diagnostics = DIAGNOSTIK ANONIM (tanpa data pribadi)
bugreport-preview-from = Dari: Freally Capture
bugreport-preview-crash-excerpt = --- kutipan crash ---


# --- Updates.tsx ---
updates-title = Pembaruan perangkat lunak
updates-checking = Memeriksa pembaruan…
updates-uptodate = Anda memakai versi terbaru.
updates-check-again = Periksa lagi
updates-available = Versi { $version } tersedia
updates-current-version = (Anda punya { $current })
updates-release-notes-label = Versi { $version } — Catatan rilis
updates-confirm = Ingin memperbarui sekarang? Unduhan diverifikasi terhadap kunci penandatangan bawaan sebelum diterapkan. Freally Capture menutup, penginstal berjalan, dan versi baru terbuka sendiri.
updates-yes-update-now = Ya, perbarui sekarang
updates-no-not-now = Tidak, nanti saja
updates-downloading = Mengunduh { $version }…
updates-starting = memulai…
updates-installed = Pembaruan terpasang.
updates-restart-now = Mulai ulang sekarang
updates-restart-later = Mulai ulang nanti
updates-try-again = Coba lagi


# --- Models.tsx ---
models-title = Komponen
models-ffmpeg-heading = FFmpeg — wire codec
models-badge-third-party = Pihak ketiga · tidak dibundel
models-ffmpeg-desc = Mesin milik Freally Capture merekam freally-video (.frec) lossless tanpa tambahan apa pun. Merekam format wire yang diharapkan platform dan pemutar — H.264/AAC (dan HEVC/AV1) dalam mp4/mkv/mov/webm — memakai FFmpeg, alat terpisah yang aplikasi ini tidak pernah sertakan: codec itu terbebani paten, jadi tetap opsional dan berlabel jelas. Ia diunduh sesuai-permintaan dari build yang dipatok di bawah, diverifikasi SHA-256 sebelum pemakaian pertama, disimpan per-pengguna, dan dijalankan sebagai proses terpisah. Lisensinya (LGPL/GPL) miliknya sendiri — lihat THIRD-PARTY-NOTICES.
models-checking = Memeriksa…
models-ffmpeg-not-installed = Tidak terpasang. Tersedia: FFmpeg { $version } dari { $source } (unduhan { $size }).
models-ffmpeg-none-pinned = Belum ada build FFmpeg yang dipatok untuk platform ini — rekaman wire-codec tidak tersedia di sini. Rekaman freally-video lossless tidak terpengaruh.
models-ffmpeg-download-verify = Unduh & verifikasi ({ $size })
models-downloading = Mengunduh…
models-download-of = dari
models-cancel = Batal
models-ffmpeg-verifying = Memverifikasi unduhan terhadap SHA-256 yang dipatok…
models-ffmpeg-extracting = Membongkar…
models-ffmpeg-ready = Terpasang & terverifikasi — { $version }
models-remove = Hapus
models-ffmpeg-retry = Coba unduh lagi
models-network-note = Unduhan adalah satu-satunya aksi jaringan di panel ini dan tidak pernah dimulai sendiri. Checksum gagal membatalkan pemasangan — aplikasi menolak menjalankan byte yang tak bisa dijaminnya.
models-cef-heading = Runtime Browser Source — Chromium (CEF)
models-cef-desc = Browser source merender halaman web (peringatan, widget, overlay) melalui Chromium Embedded Framework — runtime ~100 MB yang aplikasi ini tidak pernah sertakan. Ia diunduh sesuai-permintaan dari indeks build CEF resmi, diverifikasi terhadap SHA-1 indeks itu sebelum apa pun dibongkar, dan disimpan per-pengguna. Browser source yang merender melaluinya hadir dengan milestone-nya sendiri; ini memasang runtime yang dibutuhkannya.
models-cef-download-install = Unduh & pasang
models-cef-unsupported = CEF tidak menerbitkan build untuk platform ini — browser source tidak tersedia di sini.
models-cef-resolving = Menyelesaikan build stabil terbaru…
models-cef-verifying = Memverifikasi unduhan terhadap SHA-1 indeks…
models-cef-extracting = Membongkar runtime…
models-cef-ready = Terpasang — CEF { $version }.
models-cef-retry = Coba lagi
models-integrations-heading = Integrasi opsional
models-badge-never-bundled = Tidak pernah dibundel
models-ndi-detected = Terdeteksi
models-ndi-not-installed = Tidak terpasang
models-vst-available = Tersedia
models-vst-not-available = Tidak tersedia


# --- Recordings.tsx ---
recordings-title = Rekaman
recordings-loading = Membaca folder…
recordings-empty = Belum ada rekaman — Mulai Merekam menulis ke folder yang diatur di Output.
recordings-frec-label = lossless milik sendiri (freally-video)
recordings-remux-title = Bungkus ulang sebagai mp4 — stream copy, tanpa encode ulang, tanpa perubahan kualitas (butuh komponen FFmpeg)
recordings-trim = Pangkas
recordings-trim-title = Potong klip dari rekaman ini — potongan yang sejajar keyframe diekspor tanpa enkode ulang
recordings-verify = Verifikasi
recordings-verify-title = Periksa integritas berkas — struktur kontainer, kesinambungan, interleave A/V, durasi
recordings-verifying = Memverifikasi…
verify-dismiss = Tutup
verify-verdict-pass = { $name } — integritas baik
verify-verdict-warn = { $name } — terverifikasi dengan peringatan
verify-verdict-fail = { $name } — ditemukan masalah
verify-container = Kontainer
verify-video-continuity = Kesinambungan video
verify-audio-continuity = Kesinambungan audio
verify-av-interleave = Interleave A/V
verify-duration = Durasi
recordings-alpha-label = alfa
recordings-prores-title = Ekspor master .mov ProRes 4444 yang mempertahankan alfa (untuk penyuntingan)
recordings-qtrle-title = Ekspor .mov QuickTime Animation yang mempertahankan alfa (kompatibilitas maksimal)
trim-title = Pangkas — { $name }
trim-loading = Membaca berkas…
trim-preview-alt = Bingkai pratinjau
trim-position = Posisi pemutaran
trim-step-second-back = Mundur satu detik
trim-step-frame-back = Mundur satu bingkai
trim-step-frame-forward = Maju satu bingkai
trim-step-second-forward = Maju satu detik
trim-snap = Keyframe
trim-snap-title = Jepret ke keyframe terdekat — potongan di sana diekspor tanpa enkode ulang
trim-set-in = Titik masuk
trim-set-out = Titik keluar
trim-range-invalid = Titik keluar harus setelah titik masuk.
trim-copy-badge = ✓ Diekspor tanpa enkode ulang — titik masuk tepat di keyframe.
trim-reencode-badge = Akan dienkode ulang: titik masuk berada di antara keyframe (gunakan "Keyframe" untuk potongan tanpa rugi).
trim-export = Ekspor klip
trim-export-916 = 9:16
trim-export-916-title = Ekspor vertikal dibingkai ulang (crop tengah pada ukuran kanvas vertikal) — selalu enkode ulang
recordings-remuxing = Membungkus ulang…
recordings-remux-to-mp4 = Remux ke MP4
recordings-export-mp4-title = Dekode .frec milik sendiri dan encode ulang ke MP4 (H.264/AAC) agar diputar di pemutar apa pun — butuh komponen FFmpeg
recordings-exporting = Mengekspor…
recordings-export-mp4 = Ekspor → MP4
recordings-export-mkv-title = Dekode .frec milik sendiri dan encode ulang ke MKV agar diputar di pemutar apa pun
recordings-starting = memulai…
recordings-frames = { $done } / { $total } frame
recordings-cancel = Batal
recordings-export-cancelled = Ekspor dibatalkan.
recordings-exported-to = Diekspor ke { $path }
recordings-remuxed-to = Di-remux ke { $path }
recordings-normalize = Normalisasi
recordings-normalizing = Menormalisasi…
recordings-normalize-title = Normalisasi loudness ke target (menulis salinan)
recordings-normalized-to = Dinormalisasi ke { $path }

# --- Audio-only recording (CAP-N38) ---
audiorec-title = Hanya audio
audiorec-format = Format rekaman audio
audiorec-format-wav = WAV
audiorec-format-flac = FLAC
audiorec-format-opus = Opus
audiorec-start = Rekam audio
audiorec-stop = Hentikan
audiorec-pause = Jeda
audiorec-resume = Lanjutkan
audiorec-recording = REC { $sec }s
audiorec-saved = { $count } file trek disimpan


# --- OpenedFrec.tsx ---
openfrec-title = Buka rekaman .frec
openfrec-desc = Freally Capture merekam format .frec lossless milik sendiri — ia tidak memutarnya. Freally Player akan memutar .frec langsung saat dirilis. Untuk saat ini, ekspor ke MP4/MKV dan ia diputar di pemutar apa pun (VLC, pemutar OS Anda, apa saja).
openfrec-exported-to = Diekspor ke { $path }
openfrec-exporting = Mengekspor…
openfrec-starting = memulai…
openfrec-export-mp4 = Ekspor → MP4
openfrec-export-mkv = Ekspor → MKV


# --- VerticalCanvasDialog.tsx ---
vertical-title = Kanvas vertikal (9:16)
vertical-enable = Aktifkan kanvas kedua — dapat direkam dan di-stream terpisah dari program
vertical-scene-label = Scene yang disusun kanvas ini
vertical-width = Lebar
vertical-height = Tinggi
vertical-preview-alt = Pratinjau kanvas vertikal
vertical-note = Posisi item piksel-akurat di seluruh kanvas: pilih scene ini di rel Scene untuk menyusunnya sementara pratinjau ini menampilkan hasil vertikal. Target stream memilih kanvas ini di ⦿ Stream…; Pengaturan → Output bisa merekamnya bersama berkas utama.
vertical-close = Tutup


# --- EulaGate.tsx ---
eula-title = Freally Capture — Perjanjian Lisensi
eula-version = v{ $version }
eula-intro = Silakan baca dan terima perjanjian ini untuk memakai Freally Capture. Singkatnya: ini alat netral, dan Anda sepenuhnya bertanggung jawab atas apa yang Anda tangkap, rekam, dan siarkan — serta atas kepemilikan haknya.
eula-thanks = Terima kasih telah membaca.
eula-scroll-hint = Gulir ke akhir untuk melanjutkan.
eula-decline = Tolak & Keluar
eula-agree = Saya Setuju


# =============================================================
# --- settings ---
# =============================================================
# settings

# --- SettingsOutput.tsx ---
output-title = Pengaturan — Output
output-loading = Pengaturan masih memuat…
output-container-frec = freally-video (.frec) — lossless, milik sendiri, tidak ada yang perlu diunduh
output-container-mkv = MKV — tahan crash; remux ke mp4 nanti
output-container-mp4 = MP4 — diputar di mana saja
output-container-mov = MOV
output-container-webm = WebM (AV1 + Opus)
output-preset-lossless-label = Lossless
output-preset-lossless-title = Codec freally-video milik sendiri — bit-eksak, tanpa unduhan
output-preset-high-label = Kualitas tinggi
output-preset-high-title = MP4, encoder terbaik terdeteksi, CQ 16 nyaris-lossless, preset Kualitas
output-preset-balanced-label = Seimbang
output-preset-balanced-title = MKV, encoder terbaik terdeteksi, CQ 23, preset Seimbang
output-recording-format = Format rekaman
output-ffmpeg-warning = Format ini butuh komponen FFmpeg (wire codec — tidak dibundel). .frec lossless tidak butuh apa pun.
output-install = Pasang…
output-recordings-folder = Folder rekaman
output-folder-placeholder = Folder Video OS
output-filename-prefix = Awalan nama berkas
output-recording-template = Nama berkas rekaman
output-replay-template = Nama berkas replay
output-still-template = Nama berkas bingkai
output-template-tokens = Token: {"{prefix}"}, {"{date}"}, {"{time}"}, {"{scene}"}, {"{profile}"}, {"{canvas}"}, {"{marker-count}"}, {"{counter}"}
output-replay-folder = Folder replay
output-still-folder = Folder bingkai
output-same-folder-placeholder = Folder rekaman
output-frame-rate = Laju frame
output-fps-option = { $fps } fps
output-split-every = Pisah tiap (menit, 0 = nonaktif)
output-output-width = Lebar output (0 = kanvas; hanya format wire)
output-output-height = Tinggi output (0 = kanvas)
output-record-vertical = Rekam juga kanvas vertikal (berkas paralel “… (vertical)”; butuh kanvas 9:16 diaktifkan)
output-audio-tracks = Track audio
output-recorded-tracks-group = Track yang direkam
output-track-last-one = Setidaknya satu track harus merekam
output-record-track-on = Rekam track { $index }: aktif
output-record-track-off = Rekam track { $index }: nonaktif
output-encoder-heading = Encoder
output-video-encoder = Encoder video
output-encoder-auto = Otomatis — terbaik terdeteksi (H.264)
output-encoder-unavailable = — tidak tersedia di sini
output-preset = Preset
output-preset-quality = Kualitas
bench-open = Jalankan benchmark encoder…
bench-title = Benchmark encoder
bench-intro = Menjalankan tangga encode terukur singkat (setiap encoder terdeteksi × preset × resolusi) di mesin ini — sekitar satu menit, sepenuhnya offline, tidak ada yang keluar dari komputer. Kegagalan dicantumkan, tidak disembunyikan. Hentikan dulu stream atau rekaman.
bench-start = Mulai benchmark
bench-rerun = Jalankan lagi
bench-running = Mengukur… { $done } / { $total }
bench-cancel = Batal
bench-col-encoder = Encoder
bench-col-preset = Preset
bench-col-rung = Anak tangga
bench-col-achieved = fps
bench-col-headroom = Ruang
bench-failed = gagal
bench-rec-title = Rekomendasi (terukur)
bench-rec-body = { $encoder } pada { $preset }, { $width }×{ $height } @ { $fps } fps — terukur { $headroom }× realtime. Bitrate stream yang disarankan: { $bitrate } kbps.
bench-rec-none = Tidak ada yang bertahan realtime di mesin ini — turunkan resolusi kanvas atau fps lalu ukur lagi.
bench-apply = Terapkan ke pengaturan rekaman
bench-applied = Diterapkan ✓
output-preset-balanced-option = Seimbang
output-preset-performance = Performa
output-rate-control = Kontrol laju
output-rc-cqp = CQP (kualitas konstan)
output-rc-cbr = CBR (bitrate konstan)
output-rc-vbr = VBR (bitrate variabel)
output-cq = CQ (0–51, lebih rendah = lebih baik)
output-bitrate = Bitrate (kbps)
output-keyframe = Interval keyframe (s)
output-audio-bitrate = Bitrate audio (kbps / track)
output-iso-heading = Perekaman ISO
output-iso-explainer = Rekam sumber terpilih secara bersih, masing-masing ke berkasnya sendiri di samping program — pra-komposit, pada ukuran dan laju bingkai kanvas, sehingga setiap berkas jatuh sejajar di lini masa penyuntingan. Dua jalur nyaman di GPU kelas menengah; setiap jalur tambahan menambah satu render dan satu enkode lagi.
output-iso-none = Belum ada sumber dalam koleksi.
output-iso-source-on = Merekam "{ $name }" sebagai berkas ISO tersendiri — klik untuk berhenti
output-iso-source-off = Rekam "{ $name }" sebagai berkas ISO tersendiri
output-iso-post-filter = Rekam dengan filter sumber (pasca-filter); tanpa centang merekam sumber mentah
output-iso-format = Format ISO
output-iso-encoder = Enkoder video ISO
output-alpha-frec = Rekam dengan transparansi (alfa) — program di atas latar transparan
output-auto-export = Simpan juga MP4 yang bisa dibagikan di samping master
output-auto-export-title = Saat rekaman .frec selesai, ekspor latar menulis salinan MP4 yang bisa diputar dengan klik dua kali di sampingnya (terlihat di antrean latar). Master lossless tetap master.
output-alpha-title = Perekam mendapat render transparannya sendiri; pratinjau dan stream tetap normal. Ekspor ke ProRes 4444 atau QTRLE dari daftar rekaman — MP4/MKV meratakan alfa.
output-split-events = Mulai berkas baru juga saat… (tiap bagian mulai tepat pada peristiwa; panjang minimum 1 dtk)
output-split-on-scene = ganti adegan
output-split-on-marker = penanda
output-split-on-rundown = langkah rundown
output-auto-markers = Jatuhkan penanda bab otomatis pada peristiwa studio (ganti adegan, simpan replay, sambung ulang, bingkai jatuh, alarm, aturan)
output-auto-markers-title = Penanda bertipe masuk ke bab rekaman (mkv) atau berkas samping .chapters.txt, di samping tombol penanda manual
output-pipeline-heading = Alur pascarekam
output-pipeline-explainer = Setelah rekaman selesai, jalankan langkah-langkah ini pada berkas utama, berurutan, di latar belakang. Kumpulan aksi tertutup — sengaja tidak ada langkah "jalankan perintah". Rantai berhenti pada kegagalan pertama.
output-pipeline-enabled = Jalankan alur setelah setiap rekaman
output-pipeline-add = Tambah langkah…
output-pipeline-up = Naikkan
output-pipeline-down = Turunkan
output-pipeline-remove = Hapus langkah
output-pipeline-template = Templat ganti nama (token CAP-M25)
output-pipeline-folder = Folder
pipeline-queue = Alur pascarekam
pipeline-verify = Verifikasi
pipeline-remux = Remux ke MP4
pipeline-normalize = Normalkan kenyaringan
pipeline-rename = Ganti nama
pipeline-move = Pindahkan ke folder
pipeline-copy = Salin ke folder
pipeline-reveal = Tampilkan di pengelola berkas
pipeline-luaEvent = Beri tahu skrip Lua
output-presets = Preset:

# --- SettingsStream.tsx ---
stream-title = Pengaturan — Stream
stream-target-enabled = Target { $index } aktif
stream-target = Target { $index }
stream-remove = Hapus
stream-service = Layanan
stream-canvas = Kanvas
stream-canvas-main = Utama (program)
stream-canvas-vertical = Vertikal (9:16 — aktifkan di studio)
stream-ingest-srt = URL ingest SRT
stream-ingest-whip = URL endpoint WHIP
stream-ingest-url = URL ingest
stream-ingest-override = (timpa — kosong = preset layanan)
stream-key-srt = streamid (opsional — ditambahkan sebagai ?streamid=…; diperlakukan sebagai rahasia)
stream-key-whip = Token Bearer (opsional — dikirim sebagai header Authorization; sebuah rahasia)
stream-key-custom = Kunci stream (dari server Anda — diperlakukan sebagai rahasia)
stream-key-service = Kunci stream (dari dasbor kreator Anda — diperlakukan sebagai rahasia)
stream-key-aria = Kunci stream { $index }
stream-key-hide = Sembunyikan
stream-key-show = Tampilkan
stream-encoder = Encoder (H.264 — yang dibawa RTMP, SRT, dan WHIP semua)
stream-encoder-auto = Otomatis — encoder H.264 terbaik terdeteksi
stream-encoder-unavailable = (tidak tersedia di sini)
stream-video-bitrate = Bitrate video (kbps, CBR)
stream-audio-bitrate = Bitrate audio (kbps)
stream-fps = FPS
stream-keyframe = Interval keyframe (s)
stream-audio-track = Track audio (1–6)
stream-output-width = Lebar output (0 = kanvas)
stream-output-height = Tinggi output (0 = kanvas)
stream-add-target = + Tambah target
stream-go-live-note = Go Live menerbitkan ke setiap target yang diaktifkan sekaligus, langsung ke tiap platform. Target dengan pengaturan encoder identik berbagi satu encode.
stream-auto-record = Mulai merekam saat saya go live (rekaman tetap berhenti secara terpisah)
stream-session-report = Tulis laporan sesi (HTML + Markdown) di samping rekaman saat sesi berakhir
stream-simulator-title = Simulator jaringan (gladi)
stream-simulator-note = Hanya membentuk sink lokal gladi — melatih rekoneksi dan uplink lemah. Go Live sungguhan tidak pernah terdegradasi.
stream-simulator-profile = Profil
stream-simulator-off = Mati
stream-simulator-hotel-wifi = Wi-Fi hotel
stream-simulator-mobile-hotspot = Hotspot seluler
stream-simulator-custom = Kustom
stream-simulator-bandwidth = Bandwidth (kbps, 0 = tanpa batas)
stream-simulator-latency = Latensi (ms)
stream-simulator-jitter = Jitter (± ms)
stream-simulator-outage-every = Putus setiap (dtk, 0 = tidak pernah)
stream-simulator-outage-len = Lama putus (dtk)
stream-ffmpeg-note-before = Wire codec streaming berjalan melalui komponen ffmpeg sesuai-permintaan yang berlabel —
stream-ffmpeg-note-link = kelola di sini
stream-ffmpeg-note-after = . Rekaman lokal terus berjalan apa pun yang dilakukan stream.
stream-cancel = Batal
stream-save = Simpan

# --- SettingsReplay.tsx ---
replay-title = Pengaturan — Replay Buffer
replay-length-15s = 15 s
replay-length-30s = 30 s
replay-length-1min = 1 mnt
replay-length-2min = 2 mnt
replay-length-5min = 5 mnt
replay-quality-low = Rendah (3 Mbps)
replay-quality-standard = Standar (6 Mbps)
replay-quality-high = Tinggi (12 Mbps)
replay-length-presets = Preset panjang
replay-quality-presets = Preset kualitas
replay-length-seconds = Panjang (detik)
replay-video-bitrate = Bitrate video (kbps)
replay-fps = FPS
replay-audio-track = Track audio (1–6)
replay-note = Saat aktif, buffer menjalankan encode ringannya sendiri ke ring on-disk yang dibatasi — sekitar { $mb } MB pada pengaturan ini. Menyimpan menjahit ring tanpa encode ulang dan tak pernah menyentuh stream atau rekaman. Perubahan berlaku saat Anda mengaktifkan berikutnya.
replay-cancel = Batal
replay-save = Simpan

# --- SettingsRemote.tsx ---
remote-title = Pengaturan — Kontrol Jarak Jauh
remote-enable = Aktifkan API remote WebSocket
remote-password = Kata sandi (wajib — pengontrol mengautentikasi dengannya)
remote-password-placeholder = kata sandi untuk pengontrol Anda
remote-password-hide = Sembunyikan
remote-password-show = Tampilkan
remote-port = Port
remote-allow-lan = Izinkan koneksi LAN (default hanya mesin ini)
remote-note = Nonaktif = port tertutup. Aktif = WebSocket terlindung kata sandi di 127.0.0.1 (atau LAN Anda saat diizinkan) yang bisa mengganti scene, menjalankan transisi, memulai/menghentikan stream dan rekaman, menyimpan replay, dan mengatur bisukan/volume — aksi yang sama dengan UI, tidak lebih. Ia tidak bisa membaca berkas. Perlakukan kata sandi seperti kredensial mana pun; utamakan hanya-mesin-ini kecuali Anda memang mengontrol dari perangkat lain.
remote-password-required = Kata sandi diperlukan untuk mengaktifkan API remote.
remote-cancel = Batal
remote-save = Simpan

# --- SettingsHotkeys.tsx ---
hotkeys-title = Pengaturan — Hotkey
hotkeys-record = Mulai / hentikan rekaman
hotkeys-go-live = Go Live / Akhiri Stream
hotkeys-transition = Transisi Mode Studio
hotkeys-save-replay = Simpan Replay (N detik terakhir)
hotkeys-add-marker = Jatuhkan penanda bab (rekaman)
hotkeys-note = Hotkey bersifat global — mereka menyala saat aplikasi lain sedang fokus. Kosong = tak terikat. Tombol push-to-talk/bisukan mixer ada di menu ⋯ tiap strip. Di Linux/Wayland, hotkey global mungkin tidak tersedia (batasan kompositor) — tombolnya tetap berfungsi.
hotkeys-cancel = Batal
hotkeys-save = Simpan

# --- WorkspaceDialog.tsx ---
workspace-title = Profil & Koleksi Scene
workspace-profiles = Profil
workspace-profiles-hint = Profil adalah pengaturan Anda — target stream, output, hotkey. Ganti per acara atau per platform.
workspace-collections = Koleksi scene
workspace-collections-hint = Koleksi adalah scene + sumber Anda. Buat menggandakan yang sekarang sebagai titik awal.
workspace-active = Aktif
workspace-switch-to = Beralih ke { $name }
workspace-active-marker = ● aktif
workspace-new-name-placeholder = nama baru…
workspace-new-name-label = Nama { $title } baru
workspace-create = Buat

# --- OBS import (CAP-M02) ---
workspace-import-obs = Impor dari OBS…
workspace-import-obs-hint = Bawa masuk koleksi scene OBS (scenes.json miliknya). Koleksi Anda saat ini disimpan lebih dulu.
workspace-import-busy = Mengimpor…
workspace-pack-title = Paket koleksi scene
workspace-pack-export = Ekspor paket…
workspace-pack-exporting = Mengekspor…
workspace-pack-import = Impor paket…
workspace-pack-importing = Mengimpor…
workspace-pack-hint = Sebuah .fcappack membundel koleksi aktif beserta aset lokalnya menjadi satu berkas portabel — bagikan seluruh tata letak, tanpa server. Impor menempatkannya sebagai koleksi baru dan beralih ke sana.
workspace-pack-exported = "{ $name }" diekspor — { $bundled } aset dibundel, { $external } eksternal.
workspace-pack-imported = "{ $name }" diimpor — { $scenes } scene, { $relinked } aset ditautkan ulang, { $external } eksternal.
workspace-pack-held = { $held } sumber jaringan tiba dalam keadaan ditahan: masing-masing baru mulai saat Anda menekan ↻ Coba lagi-nya.
workspace-compare = Bandingkan & gabungkan…
compare-title = Bandingkan & gabungkan
compare-intro = Bandingkan koleksi aktif dengan koleksi lain dan tarik hanya perubahan yang Anda pilih. Tidak ada yang keluar dari mesin ini.
compare-target-label = Bandingkan dengan
compare-target-none = Pilih koleksi…
compare-target-pack = Dari berkas paket…
compare-against = vs { $name }
compare-comparing = Membandingkan…
compare-no-diff = Tidak ada perbedaan — koleksi cocok.
compare-select-all = Pilih semua
compare-clear = Bersihkan
compare-merge-hint = Memilih scene juga membawa sumber yang digunakannya.
compare-sources-title = Sumber
compare-scenes-title = Scene
compare-kind-added = Ditambahkan
compare-kind-removed = Dihapus
compare-kind-modified = Diubah
compare-renamed = sebelumnya "{ $from }"
compare-reordered = ditata ulang
compare-apply = Terapkan { $count }
compare-apply-none = Pilih perubahan untuk diterapkan
compare-applying = Menerapkan…
compare-aspect-source = sumber
compare-aspect-transform = posisi
compare-aspect-visibility = visibilitas
compare-aspect-outputs = keluaran
compare-aspect-filters = filter
compare-aspect-lock = kunci
compare-aspect-blend = pencampuran
compare-aspect-scaling = penskalaan
compare-aspect-backdrop = latar
compare-aspect-reveal = penampakan
compare-aspect-name = nama
compare-aspect-settings = pengaturan
compare-aspect-audio = audio
workspace-snapshots = Snapshot…
snapshots-title = Snapshot
snapshots-intro = Titik simpan bernama dari koleksi ini yang bisa Anda tuju kembali — disimpan dengan sengaja, di luar simpan otomatis dan urungkan. Disimpan secara lokal.
snapshots-name-placeholder = Beri nama titik simpan ini…
snapshots-create = Simpan snapshot
snapshots-empty = Belum ada snapshot — simpan satu untuk menyimpan titik simpan bernama yang bisa Anda tuju kembali.
snapshots-usage = { $count } dari { $cap } disimpan · { $size }
snapshots-scenes = { $scenes } scene · { $sources } sumber
snapshots-restore = Pulihkan
snapshots-compare = Bandingkan
snapshots-delete = Hapus snapshot
snapshots-delete-aria = Hapus snapshot "{ $name }"
snapshots-restore-confirm = Pulihkan snapshot ini? Tata letak Anda saat ini disimpan sebagai snapshot terlebih dahulu.

# --- Phase 8 (backup / theme editor / dock presets / settings search / quick actions) ---
workspace-backup = Cadangkan & pulihkan…
backup-title = Cadangkan & pulihkan
backup-intro = Simpan seluruh studio Anda — pengaturan, profil, koleksi scene — ke satu file, dan pulihkan di sini atau di mesin baru.
backup-export = Ekspor cadangan…
backup-exporting = Mengekspor…
backup-exported = Mencadangkan { $collections } koleksi dan { $profiles } profil ({ $size }).
backup-restore = Pulihkan dari cadangan…
backup-secrets-note = Kunci stream dan kata sandi tidak pernah disertakan dalam cadangan — masukkan kembali setelah memulihkan.
backup-restore-from = Cadangan dibuat { $created } (v{ $version })
backup-restore-settings = Pengaturan
backup-restore-collections = Koleksi scene ({ $count })
backup-restore-profiles = Profil ({ $count })
backup-restore-apply = Pulihkan yang dipilih
backup-restoring = Memulihkan…
backup-restored = Dipulihkan.
backup-restart-note = Mulai ulang Freally Capture untuk memuat koleksi dan profil yang dipulihkan.
backup-cancel = Batal
theme-editor-title = Palet khusus
theme-color-bg = Latar
theme-color-panel = Panel
theme-color-text = Teks
theme-color-muted = Redup
theme-color-accent = Aksen
theme-color-accent2 = Aksen 2
theme-contrast-text-bg = Teks di latar
theme-contrast-text-panel = Teks di panel
theme-contrast-muted-bg = Redup di latar
theme-contrast-accent-bg = Aksen di latar
theme-contrast-low = (target ≥ { $min }:1)
theme-reset = Setel ulang ke gelap
theme-export = Ekspor .fctheme…
theme-import = Impor .fctheme…
workspace-dock-presets = Tata letak dok
workspace-dock-preset-placeholder = Simpan tata letak saat ini sebagai…
workspace-dock-preset-save = Simpan
workspace-dock-preset-apply = Beralih ke “{ $name }”
workspace-dock-preset-delete = Hapus tata letak “{ $name }”
workspace-dock-presets-hint = Sebuah tata letak mengingat dok statistik dan orientasi mixer. Klik salah satu untuk beralih ke sana.
settings-search-placeholder = Cari pengaturan…
settings-search-none = Tidak ada pengaturan yang cocok.
settings-changed = Berubah sejak dibuka
menu-tools-quick-actions = Tindakan cepat…
menu-tools-featured-chat = Pesan Chat Unggulan…
quick-actions-title = Tindakan cepat
quick-actions-empty = Belum ada tombol — klik Edit untuk menambahkan.
quick-actions-edit = Edit
quick-actions-done = Selesai
quick-actions-add-page = Halaman
quick-actions-label = Label tombol
quick-actions-color = Warna tombol
quick-actions-add = Tambah tombol
quick-actions-remove = Hapus “{ $name }”
quick-actions-delete-page = Hapus “{ $name }”
quick-actions-hint = Tombol menjalankan perintah studio yang sama seperti hotkey dan panel LAN — scene, makro, dan pad soundboard juga. Tombol perintah juga muncul di panel LAN.
quick-actions-cmd-transition = Transisi
quick-actions-cmd-startStream = Go Live
quick-actions-cmd-stopStream = Akhiri stream
quick-actions-cmd-startRecording = Mulai merekam
quick-actions-cmd-stopRecording = Hentikan rekaman
quick-actions-cmd-pauseRecording = Jeda rekaman
quick-actions-cmd-addMarker = Tambah penanda
quick-actions-cmd-armReplay = Aktifkan replay
quick-actions-cmd-saveReplay = Simpan replay
quick-actions-cmd-setStudioMode = Alihkan Mode Studio
quick-actions-cmd-scene = Beralih ke scene…
quick-actions-cmd-macro = Jalankan makro…
quick-actions-cmd-soundboard = Pad soundboard…
quick-actions-value-scene = Nama scene
quick-actions-value-macro = Nama makro
quick-actions-value-soundboard = ID pad
teleprompter-stop = Berhenti
about-portable-on = Mode portabel: aktif — semua data aplikasi disimpan di sebelah aplikasi.
about-portable-off = Mode portabel: nonaktif. Tambahkan berkas "{ $marker }" di sebelah aplikasi untuk menjalankannya sepenuhnya mandiri (mode flash disk USB).
about-portable-data = Folder data: { $path }
workspace-import-title = "{ $name }" diimpor
workspace-import-summary = { $scenes } scene · { $sources } sumber · { $items } item
workspace-import-dismiss = Tutup
workspace-import-clean = Semuanya terimpor dengan baik.
workspace-import-geometry-caveat = Ukuran dan posisi disesuaikan dari tata letak OBS — periksa tiap scene dan pilih ulang perangkat tangkapan.
workspace-import-notes-title = Diimpor dengan catatan
workspace-import-skipped-title = Tidak diimpor
import-note-needsReselect = Pilih ulang perangkat/monitor/jendela
import-note-gameCaptureAsWindow = Game Capture → Window Capture
import-note-referencesFile = Periksa jalur berkas
import-note-filterDropped = Beberapa filter tidak didukung
import-note-geometryApproximated = Posisi/ukuran diperkirakan
import-skip-unsupportedKind = Tidak ada tipe sumber setara
import-skip-group = Grup belum didukung

# --- Missing-file doctor (CAP-M03) ---
palette-doctor = Tautkan ulang berkas yang hilang…
doctor-title = Berkas hilang
doctor-scanning = Memindai…
doctor-all-good = Semua berkas yang dirujuk ada. Tidak ada yang perlu ditautkan ulang.
doctor-intro = { $count } berkas yang dirujuk tidak ditemukan di komputer ini. Tunjukkan lokasi baru masing-masing — setiap scene yang memakainya diperbaiki sekaligus.
doctor-relinked = { $count } rujukan ditautkan ulang.
doctor-uses = dipakai { $count }×
doctor-locate = Temukan…
doctor-locate-folder = Cari di folder…
doctor-locate-folder-hint = Pilih folder; setiap berkas hilang dicocokkan berdasarkan nama dan ditautkan ulang.
doctor-kind-image = gambar
doctor-kind-media = media
doctor-kind-slideshow = tayangan slaid
doctor-kind-font = fon
doctor-kind-lut = LUT
doctor-kind-mask = topeng
history-relinkFiles = Tautkan ulang berkas

# --- ScriptsDialog.tsx ---
scripts-title = Skrip (Lua)
scripts-empty = Belum ada skrip — tambahkan berkas .lua. Lihat scripts/sample.lua untuk API-nya: bereaksi terhadap peristiwa go-live/scene/rekaman dan jalankan perintah yang sama dengan API remote.
scripts-enable = Aktifkan { $path }
scripts-remove = Hapus { $path }
scripts-path-label = Path skrip
scripts-add = Tambah
scripts-note = Skrip berjalan dalam sandbox — tanpa akses berkas atau OS; mereka hanya bisa memanggil perintah studio yang sama dengan API remote (ganti scene, transisi, rekam/stream/replay, bisukan). Kesalahan skrip dicatat dan dibendung. Perubahan berlaku dalam sedetik.
scripts-error-not-lua = Arahkan ke berkas .lua.

# --- BrowserDock.tsx ---
browser-dock-title = Dok browser
browser-dock-empty = Belum ada dok — tambahkan popout chat, halaman peringatan, atau tombol web Companion Anda.
browser-dock-open = Buka
browser-dock-remove = Hapus { $name }
browser-dock-name-placeholder = nama (mis. Twitch Chat)
browser-dock-name-label = Nama dok
browser-dock-url-label = URL dok
browser-dock-note = Dok terbuka sebagai jendela tersendiri yang bisa Anda letakkan di samping studio. Halaman tidak mendapat akses ke aplikasi — hanya merender. Hanya URL http(s); dok terbuka hanya saat Anda klik Buka.
browser-dock-error-name = Beri nama dok (mis. Twitch Chat).
browser-dock-error-url = URL dok harus dimulai dengan http:// atau https://.

# --- studio-preview-pane ---
studio-preview-label = Pratinjau Mode Studio
studio-preview-heading = Pratinjau
studio-preview-hint = klik sebuah scene untuk memuatnya di sini
studio-preview-empty = Pratinjau akan muncul di sini.
studio-preview-mirrors = mencerminkan program
studio-preview-transition-select = Transisi
studio-preview-duration = Durasi transisi (ms)
studio-preview-commit-title = Tayangkan Pratinjau → Program lewat transisi (penonton melihatnya)
studio-preview-transitioning = Bertransisi…
studio-preview-transition-button = Transisi ⇄
studio-preview-luma-placeholder = gambar sapuan skala abu-abu (png/jpg)
studio-preview-luma-label = Gambar Sapuan Luma
studio-preview-browse = Telusuri…
studio-preview-filter-images = Gambar
studio-preview-filter-video = Video
studio-preview-stinger-placeholder = video stinger (ProRes 4444 .mov mempertahankan alfanya)
studio-preview-stinger-label = Berkas video Stinger
studio-preview-stinger-cut-label = Titik potong Stinger (ms)
studio-preview-stinger-cut-title = Saat pergantian scene terjadi di balik stinger (ms ke dalam transisi)
studio-preview-stinger-matte-label = Track matte
studio-preview-stinger-matte-title = Cara stinger track-matte mengemas transparansi: fill dan matte-nya berdampingan (horizontal) atau bertumpuk (vertikal)
studio-preview-stinger-duck-label = Duck program
studio-preview-stinger-duck-title = Duck audio program di bawah audio milik stinger saat diputar (0 = nonaktif)
studio-preview-stinger-duck-unit = dB

# --- transition kinds (rendered from TRANSITION_KINDS in api/types.ts) ---
transition-kind-cut = Potong
transition-kind-fade = Pudar
transition-kind-slide-left = Geser ←
transition-kind-slide-right = Geser →
transition-kind-slide-up = Geser ↑
transition-kind-slide-down = Geser ↓
transition-kind-swipe-left = Usap ←
transition-kind-swipe-right = Usap →
transition-kind-luma-linear = Sapuan Luma (linear)
transition-kind-luma-radial = Sapuan Luma (radial)
transition-kind-luma-horizontal = Sapuan Luma (horizontal)
transition-kind-luma-diamond = Sapuan Luma (belah ketupat)
transition-kind-luma-clock = Sapuan Luma (jam)
transition-kind-image = Sapuan Gambar (kustom)
transition-kind-stinger = Stinger (video)
transition-kind-move = Pindah (morph)

# --- stinger track-matte modes (rendered from STINGER_MATTES in api/types.ts) ---
stinger-matte-none = Tidak ada
stinger-matte-horizontal = Berdampingan
stinger-matte-vertical = Bertumpuk

# --- stream services (rendered from STREAM_SERVICES in api/types.ts) ---
stream-service-twitch = Twitch
stream-service-youtube = YouTube
stream-service-kick = Kick
stream-service-facebook = Facebook
stream-service-trovo = Trovo
stream-service-custom = Kustom (RTMP/RTMPS)
stream-service-srt = SRT (swakelola)
stream-service-whip = WHIP (WebRTC)

# --- about (TASK-907) ---
about-title = Tentang
about-tagline = Rekam dan stream seperti studio — tanpa akun, tanpa cloud.
about-version = Versi
about-created-by = Dibuat oleh
about-project-started = Proyek dimulai
about-first-stable = Rilis stabil pertama
about-first-stable-pending = Belum — 1.0.0 sedang dalam proses
about-platform = Platform
about-local-first = Freally Capture berjalan sepenuhnya di mesin Anda. Tanpa akun, tanpa telemetri, tanpa cloud — satu-satunya hal yang meninggalkan komputer Anda adalah stream yang Anda pilih untuk dikirim.
about-website = Situs web
about-issues = Laporkan masalah
about-license = Lisensi
about-eula = EULA
about-third-party = Pemberitahuan pihak ketiga
about-check-updates = Periksa pembaruan…

# --- unified settings modal (TASK-906) ---
settings-title = Pengaturan
settings-language-section = Bahasa
settings-language = Bahasa antarmuka
settings-language-system = Default sistem
settings-language-note = Bahasa yang Anda pilih di sini akan diingat. “Default sistem” mengikuti sistem operasi Anda. Teks yang belum diterjemahkan kembali ke bahasa Inggris.
settings-appearance-section = Tampilan
settings-theme = Tema
settings-theme-dark = Gelap
settings-theme-light = Terang
settings-theme-custom = Kustom
settings-accent = Aksen
settings-general-section = Umum
settings-show-stats-dock = Tampilkan dok statistik
settings-open-about = Tentang…
# --- command palette (TASK-904) ---
palette-title = Palet perintah
palette-search = Cari scene, sumber, dan aksi
palette-placeholder = Cari scene, sumber, aksi…
palette-no-results = Tidak ada yang cocok dengan “{ $query }”
palette-hint = ↑ ↓ untuk berpindah · Enter untuk menjalankan · Esc untuk menutup
palette-group-scenes = Scene
palette-group-sources = Sumber
palette-group-actions = Aksi
palette-transition = Transisi Pratinjau → Program
palette-save-replay = Simpan replay
palette-add-marker = Jatuhkan penanda bab
palette-vertical-canvas = Kanvas vertikal (9:16)…

# --- first-run wizard (TASK-903 + TASK-905) ---
wizard-title = Selamat datang di Freally Capture
wizard-welcome = Dua langkah singkat: periksa kemampuan mesin Anda, lalu mulai sebuah scene. Hanya sekitar tiga puluh detik, dan semuanya bisa Anda ubah nanti.
wizard-local-first = Tidak ada apa pun di sini yang meninggalkan komputer Anda. Freally Capture tanpa akun, tanpa telemetri, dan tanpa cloud.
wizard-start = Mulai
wizard-skip = Lewati
wizard-hardware-title = Kemampuan mesin Anda
wizard-probing = Memeriksa kartu grafis dan prosesor Anda…
wizard-encoder = Encoder
wizard-canvas = Kanvas
wizard-bitrate = Bitrate
wizard-probe-found = Ditemukan: { $gpus } · { $cores } inti fisik
wizard-no-gpu = tanpa GPU khusus
wizard-apply = Gunakan pengaturan ini
wizard-keep-current = Pertahankan yang saya punya
wizard-template-title = Mulai dengan sebuah scene
wizard-template-screen = Tangkap layar saya
wizard-template-screen-note = Menambahkan Tangkapan Layar dari monitor utama Anda. Tempat paling umum untuk memulai.
wizard-template-empty = Mulai kosong
wizard-template-empty-note = Sebuah scene kosong. Tambahkan sumber sendiri dengan tombol +.
wizard-done = Anda sudah siap.
wizard-done-hint = Tekan Ctrl+K kapan saja untuk mencari scene, sumber, dan aksi. Pengaturan ada di balik tombol ⚙.
wizard-close = Mulai streaming

# --- auto-config reasons (rendered by the wizard; keys come from Rust) ---
autoconfig-reason-hardware = Kartu grafis Anda bisa meng-encode video sendiri, sehingga prosesor tetap bebas untuk sisa studio.
autoconfig-reason-software = Tidak ada encoder perangkat keras yang bisa dipakai, jadi prosesor yang akan meng-encode. Itu tetap berfungsi, hanya lebih membebani CPU.
autoconfig-reason-quality-hardware = 1080p pada 60 frame per detik, dengan bitrate yang diterima setiap platform besar.
autoconfig-reason-quality-software = 30 frame per detik, karena encoding perangkat lunak pada 60 menjatuhkan frame di sebagian besar prosesor.
autoconfig-reason-quality-low-cores = Bitrate lebih rendah, karena prosesor ini punya sedikit inti dan encoding perangkat lunak akan berebut dengan kompositor untuknya.

# --- screen-reader announcements (TASK-901, aria-live) ---
announce-recording-started = Rekaman dimulai
announce-recording-paused = Rekaman dijeda
announce-recording-stopped = Rekaman dihentikan
announce-live-started = Anda sedang tayang langsung
announce-live-ended = Siaran berakhir
announce-reconnecting = Koneksi terputus, menyambung ulang
announce-stream-failed = Siaran gagal
announce-frames-dropped = { $count } frame terjatuh

# CAP-M01 — undo/redo edit history
palette-undo = Urungkan
palette-redo = Ulangi
palette-edit-history = Riwayat penyuntingan…
history-title = Riwayat penyuntingan
history-empty = Belum ada yang bisa diurungkan.
history-current = Keadaan saat ini
history-close = Tutup
history-addScene = Tambah adegan
history-renameScene = Ganti nama adegan
history-removeScene = Hapus adegan
history-reorderScene = Susun ulang adegan
history-addSource = Tambah sumber
history-removeSource = Hapus sumber
history-reorderSource = Susun ulang sumber
history-renameSource = Ganti nama sumber
history-transformSource = Pindahkan sumber
history-toggleVisibility = Alihkan visibilitas
history-toggleOutputVisibility = Alihkan visibilitas keluaran
history-toggleLock = Alihkan kunci
history-setBlendMode = Ubah mode campuran
history-editSourceProperties = Edit properti
history-applyLayout = Atur tata letak
history-moveToSeat = Pindah ke tempat
history-groupSources = Kelompokkan sumber
history-ungroupSources = Pisahkan grup
history-toggleGroupVisibility = Alihkan grup
history-setSceneAudio = Audio adegan
history-setVerticalCanvas = Kanvas vertikal
history-addFilter = Tambah filter
history-removeFilter = Hapus filter
history-reorderFilter = Susun ulang filter
history-editFilter = Edit filter
history-toggleFilter = Alihkan filter
history-setVolume = Sesuaikan volume
history-toggleMute = Alihkan bisu
history-setMonitor = Ubah pemantauan
history-setTracks = Ubah trek
history-setSyncOffset = Sesuaikan sinkron A/V
history-setAudioHotkeys = Pintasan audio

# CAP-M04 — alignment aids
settings-alignment-section = Bantuan perataan
settings-smart-guides = Panduan cerdas (jepret saat menyeret)
settings-safe-areas = Hamparan area aman
settings-rulers = Penggaris
align-group = Ratakan ke kanvas
align-left = Ratakan kiri
align-hcenter = Tengahkan horizontal
align-right = Ratakan kanan
align-top = Ratakan atas
align-vcenter = Tengahkan vertikal
align-bottom = Ratakan bawah

# --- Arrange + custom guides (CAP-M04 follow-on) ---
arrange-group = Ratakan & distribusikan pilihan
arrange-left = Ratakan tepi kiri
arrange-hcenter = Tengahkan horizontal
arrange-right = Ratakan tepi kanan
arrange-top = Ratakan tepi atas
arrange-vcenter = Tengahkan vertikal
arrange-bottom = Ratakan tepi bawah
distribute-h = Distribusikan horizontal
distribute-v = Distribusikan vertikal
guides-group = Panduan
guides-add-v = Tambah panduan vertikal
guides-add-h = Tambah panduan horizontal
guides-clear = Hapus semua panduan
history-arrangeItems = Susun item
history-editGuides = Edit panduan

# CAP-M05 — edit transform + copy/paste
transform-title = Edit transformasi — { $name }
transform-anchor = Jangkar
transform-x = X
transform-y = Y
transform-w = W
transform-h = H
transform-rotation = Rotasi
transform-crop = Pangkas
transform-crop-left = Kiri
transform-crop-top = Atas
transform-crop-right = Kanan
transform-crop-bottom = Bawah
transform-no-size = Ukuran dan pangkas tersedia setelah sumber melaporkan dimensinya.
transform-copy = Salin transformasi
transform-paste = Tempel transformasi
transform-close = Tutup
filters-copy = Salin filter ({ $count })
filters-paste = Tempel filter ({ $count })
palette-edit-transform = Edit transformasi…
history-pasteFilters = Tempel filter

# CAP-M26 — keying workbench
workbench-title = Meja keying — { $name }
workbench-mode-keyed = Ter-key
workbench-mode-source = Sumber
workbench-mode-matte = Matte
workbench-mode-split = Terbagi
workbench-eyedropper = Pipet
workbench-eyedropper-hint = Klik sumber untuk mengambil warna kunci.
workbench-loupe = Lup
workbench-split = Pembagian
workbench-preview-alt = Pratinjau meja keying
workbench-tune = Setel
workbench-close = Tutup

# CAP-M06 — multiview monitor
multiview-title = Multiview
multiview-program = PGM
multiview-preview = PVW
multiview-hint-cut = Klik adegan untuk beralih ke sana.
multiview-hint-stage = Klik adegan untuk menyiapkannya di pratinjau.
palette-multiview = Monitor multiview

# CAP-M07 — projectors
projector-title = Buka proyektor
projector-source = Sumber
projector-target-program = Program
projector-target-preview = Pratinjau
projector-target-scene = Scene…
projector-target-source = Sumber…
projector-target-multiview = Multiview
projector-which-scene = Scene mana
projector-which-source = Sumber mana
projector-none = Tidak ada yang ditampilkan
projector-display = Layar
projector-windowed = Jendela mengambang (layar ini)
projector-display-option = Layar { $n } — { $w }×{ $h }
projector-primary = (utama)
projector-open = Buka
projector-cancel = Batal
projector-exit-hint = Tekan Esc untuk keluar
palette-projector = Buka proyektor…

# CAP-M08 — still-frame grab
palette-still = Ambil bingkai…
still-saved-toast = Bingkai disimpan: { $name }
still-failed-toast = Gagal mengambil bingkai: { $error }
hotkeys-still = Ambil bingkai

# CAP-M13 — source health dashboard
palette-source-health = Kesehatan sumber…
palette-av-sync = Kalibrasi sinkron A/V…
palette-hotkey-audit = Peta hotkey…
palette-featured-chat = Pesan chat unggulan…
featured-chat-title = Pesan chat unggulan
featured-chat-intro = Sematkan baris chat terbaru sebagai banner bawah di program — penonton stream dan rekaman melihatnya. Sematan hilang saat mulai ulang; warna tetap tersimpan.
featured-chat-empty = Belum ada chat — tambahkan sumber Chat Overlay dan arahkan ke channel Anda; baris akan muncul di sini saat tiba.
featured-chat-pinned = Di program:
featured-chat-pin = Tampilkan
featured-chat-clear = Hapus
featured-chat-bg = Warna banner
featured-chat-text = Warna teks
featured-chat-note = Banner berada di bawah-tengah, di atas semua adegan — hapus untuk menurunkannya dari siaran.
health-title = Kesehatan Sumber
health-col-source = Sumber
health-col-state = Status
health-col-resolution = Resolusi
health-col-fps = FPS
health-col-last-frame = Bingkai terakhir
health-col-dropped = Terbuang
health-col-retries = Mulai ulang
health-col-actions = Tindakan
health-state-live = Langsung
health-state-waiting = Menunggu
health-state-error = Kesalahan
health-state-inactive = Tidak aktif
health-restart = Mulai ulang
health-properties = Properti
health-empty = Koleksi ini belum memiliki sumber.
health-seconds = { $value } dtk

# CAP-M23 — quit guard + orderly shutdown
quit-title = Keluar dari Freally Capture?
quit-body = Keluar sekarang akan melakukan hal berikut dengan aman, secara berurutan:
quit-consequence-stream = Mengakhiri siaran langsung dan memutus sambungan dari layanan.
quit-consequence-recording = Menghentikan rekaman dan memfinalkan berkasnya.
quit-consequence-replay = Mematikan replay buffer — rekaman replay yang belum disimpan akan dibuang.
quit-confirm = Keluar dengan aman
quit-quitting = Menutup…
quit-cancel = Batal

# CAP-M11 — crash-safe recording salvage
salvage-title = Pulihkan rekaman yang terputus?
salvage-body = Sesi terakhir berakhir tiba-tiba saat rekaman ini masih ditulis. Perbaikan membuat salinan yang dapat diputar di samping aslinya — berkas asli tidak pernah diubah.
salvage-repair = Perbaiki
salvage-repairing = Memperbaiki…
salvage-done = Diperbaiki
salvage-repaired = Diperbaiki → { $name }
salvage-failed = Perbaikan gagal: { $error }
salvage-dismiss = Nanti saja

# CAP-M12 — mid-session encoder failover
fallback-toast-stream = Kesalahan encoder — beralih dari { $from } ke { $to }. Siaran tersambung kembali dan tetap berjalan.
fallback-toast-recording = Kesalahan encoder — beralih dari { $from } ke { $to }. Rekaman berlanjut di berkas baru.
fallback-note = Encoder cadangan: { $from } → { $to }

# CAP-M10 — broadcast safety alarms
alarm-silentAudio = Audio program menjadi sunyi
alarm-clipping = Audio program mengalami clipping
alarm-black = Gambar program hitam
alarm-frozen = Gambar program tidak berubah beberapa saat
alarm-lowDisk = Ruang disk: tersisa sekitar { $minutes } mnt pada bitrate saat ini
alarm-dismiss = Tutup alarm
alarm-cleared = Teratasi: { $alarm }

# CAP-M22 — panic button
palette-panic = Panik — potong ke slate privasi
panic-banner-title = Panik
panic-banner-body = Program menampilkan slate privasi; semua audio dibisukan dan penangkapan dihentikan. Siaran dan rekaman tetap berjalan.
panic-restore = Pulihkan…
panic-restore-confirm = Pulihkan program?
panic-restore-yes = Pulihkan
panic-restore-cancel = Batal
hotkeys-panic = Panik (slate privasi)
hotkeys-timer-toggle = Mulai/jeda semua timer
hotkeys-timer-reset = Reset semua timer
panic-slate-color = Warna slate panik
panic-slate-image = Gambar slate panik
panic-slate-image-placeholder = Jalur gambar opsional

# CAP-M24 — redacted diagnostics bundle
diag-title = Bundel diagnostik
diag-intro = Ekspor .zip tersunting (snapshot konfigurasi, probe encoder, statistik terbaru — rahasia, jalur, dan nama tidak pernah disertakan) untuk dilampirkan manual ke issue GitHub. Tidak ada yang dikirim.
diag-preview = Lihat isi
diag-hide-preview = Sembunyikan pratinjau
diag-export = Ekspor .zip
diag-exported = Diekspor: { $path }

# CAP-M09 — go-live pre-flight checklist
preflight-title = Pra-siaran
preflight-intro = Setiap butir pemblokir harus hijau; sisanya pengingat jujur.
preflight-item-targets = Target siaran dikonfigurasi (kunci/URL)
preflight-item-encoder = Encoder yang dapat dipakai tersedia
preflight-item-sources = Semua sumber sehat
preflight-item-disk = Ruang disk untuk rekaman
preflight-item-mic = Meter mikrofon
preflight-item-desktopAudio = Meter audio desktop
preflight-item-replay = Replay buffer siaga
preflight-targets-detail = { $count } aktif
preflight-sources-detail = { $count } sumber bermasalah
preflight-disk-detail = ~{ $minutes } mnt pada bitrate saat ini
preflight-fix-stream = Pengaturan siaran…
preflight-fix-components = Komponen…
preflight-fix-sources = Kesehatan sumber…
preflight-fix-replay = Siagakan
preflight-optional = opsional
preflight-hold = Tahan Go Live sampai semua hijau
preflight-cancel = Batal
preflight-go-anyway = Tetap siaran
preflight-go-live = Siaran


# =============================================================
# --- Scene backdrop (wallpaper) + Flip filter ---
# =============================================================
scenes-backdrop = Latar
scenes-backdrop-aria = Latar { $name }
backdrop-title = Latar — { $name }
backdrop-hint = Wallpaper yang terpasang di belakang semua isi adegan ini — gambar, GIF animasi, atau video berulang. Tangkapan Anda selalu di atasnya; gulir di kanvas untuk memperbesar.
backdrop-choose = Pilih gambar atau video…
backdrop-remove = Hapus latar
backdrop-none = Belum ada latar.
backdrop-position = Posisi
backdrop-split-full = Seluruh kanvas
backdrop-split-fit = Muat
backdrop-split-left = Separuh kiri
backdrop-split-right = Separuh kanan
backdrop-split-top = Separuh atas
backdrop-split-bottom = Separuh bawah
backdrop-sync = Mulai pemutaran saat perekaman dimulai
backdrop-sync-hint = Bertahan di bingkai pertama sampai Anda merekam; setiap take memutar video dari awal.
backdrop-preview-play = Putar pratinjau
backdrop-preview-pause = Jeda pratinjau
backdrop-filter-all = Latar (gambar & video)
backdrop-filter-images = Gambar
backdrop-filter-media = Video & GIF
sources-backdrop-badge = Wallpaper latar (terpasang paling bawah)
sources-backdrop-pinned = Latar tetap terpasang di paling bawah
filters-name-flip = Balik
filters-flip-horizontal = Horizontal
filters-flip-vertical = Vertikal
history-setSceneBackdrop = Atur latar
history-setBackdropSplit = Pindahkan latar
history-setBackdropSync = Sinkronisasi latar dengan rekaman
backdrop-scrub = Posisi pemutaran
backdrop-loop = Ulang
backdrop-reverse = Putar terbalik
backdrop-reverse-hint = Mode terbalik membuat salinan terbalik sekali saja (video memerlukan komponen ffmpeg; GIF langsung terbalik) — peralihan pertama bisa lama pada file panjang.
filters-scaling = Penskalaan
filters-scaling-hint = Mode pixel-perfect untuk konten retro/piksel; Bulat juga mengunci ukuran gambar ke kelipatan utuh (gagang menampilkan ukuran logis).
filters-scaling-auto = Halus
filters-scaling-nearest = Tetangga terdekat
filters-scaling-integer = Bulat (kelipatan utuh)
filters-scaling-sharp = Bilinear tajam
history-setScaling = Ubah penskalaan
hotkeys-zoom-100 = Zoom: reset (100%)
hotkeys-zoom-150 = Zoom: perbesar ke 150%
hotkeys-zoom-200 = Zoom: perbesar 2×
sources-follow-title = Ikuti kursor saat zoom (Windows; gulir di kanvas untuk memperbesar)
sources-follow-item = Alihkan ikuti-kursor untuk { $name }
filters-autocrop = ✂ Pangkas bilah hitam otomatis
filters-autocrop-title = Memindai bingkai berikutnya untuk bilah letterbox/pillarbox dan memangkasnya (bisa dibatalkan). Adegan gelap tidak pernah dipangkas.
filters-autocrop-follow = Periksa ulang saat resolusi berubah
history-autoCrop = Pangkas bilah hitam otomatis
sources-link-audio = Tangkap juga audio aplikasi ini (tertaut: menyembunyikan membisukan, menghapus jendela ikut menghapus)
history-addLinkedWindow = Tambah jendela + audio tertaut
sources-hdr-title = Layar ini HDR — buka tone map (kanvas tetap SDR)
sources-hdr-item = Tone map HDR untuk { $name }
sources-hdr-dialog-title = HDR → SDR — { $name }
sources-hdr-hint = Layar ini mengeluarkan HDR. Tanpa tone map, area terang terpotong dan tangkapan tampak pudar di kanvas SDR. Perubahan berlaku pada bingkai berikutnya.
sources-hdr-enable-suggested = Aktifkan yang disarankan (maxRGB, 200 nit)
sources-hdr-operator = Operator
sources-hdr-op-clip = Klip (mati)
sources-hdr-op-maxrgb = maxRGB (menjaga rona)
sources-hdr-op-reinhard = Reinhard
sources-hdr-op-bt2408 = Lutut BT.2408 (SDR persis)
sources-hdr-paper-white = Putih kertas
sources-hdr-nits = nit
projector-target-passthrough = Monitor passthrough (latensi rendah)
projector-which-device = Perangkat
projector-passthrough-none = Tambahkan dulu layar, jendela, atau perangkat tangkap.
projector-passthrough-about = Bingkai mentah perangkat — tanpa adegan, tanpa filter, tanpa compositor. Menampilkan latensi terukur; audio tetap dimonitor lewat strip mixer.
projector-passthrough-hint = Passthrough — Esc menutup
projector-latency = { $ms } ms
projector-latency-measuring = mengukur…
automation-title = Otomasi — aturan, makro & variabel
automation-about = Rules run studio actions when something happens. Actions come from one fixed list — the same commands the remote API exposes — so a rule can never name a file, run a program, or reach the network. Every rule ships off; nothing runs until you enable it.
automation-rules = Aturan
automation-add-rule = + Rule
automation-no-rules = No rules yet.
automation-new-rule = New rule
automation-enabled = Aktif
automation-rule-name = Rule name
automation-remove = Remove
automation-when = Ketika
automation-then-run = lalu jalankan
automation-no-macro = (no macro)
automation-macros = Makro
automation-add-macro = + Macro
automation-no-macros = No macros yet.
automation-new-macro = New macro
automation-macro-name = Macro name
automation-hotkey = Hotkey
automation-hotkey-placeholder = Ctrl+Shift+M
automation-run = Jalankan
automation-add-action = + Action…
automation-add-wait = + Wait
automation-repeat = Repeat
automation-variables = Variabel studio
automation-variables-about = Use {"{{"}name{"}}"} in any Text source — it updates live when a macro sets the value.
automation-var-name = name
automation-var-value = value
automation-set-var = Set
automation-trigger-scene = scene switches to
automation-trigger-stream = streaming
automation-trigger-recording = recording
automation-trigger-source-error = a source errors
automation-trigger-audio = audio level
automation-trigger-idle = system idle for
automation-trigger-focus = window focus is
automation-trigger-time = time of day
automation-trigger-file = file changes
automation-scene-name = scene name
automation-starts = starts
automation-stops = stops
automation-any-source = (any source)
automation-source-name = source name
automation-rises-above = rises above
automation-falls-below = falls below
automation-threshold = threshold in dB
automation-idle-seconds = idle seconds
automation-seconds-windows = s (Windows only)
automation-exe = executable name
automation-windows-only = (Windows only)
automation-time = time (HH:MM)
automation-file = file path
rundown-title = Rundown acara
rundown-about = An ordered list of steps — a scene and how long it holds. Advance by hand, or let it advance itself. Running the rundown switches scenes the ordinary way (undoable); it never edits your scenes.
rundown-start = Mulai
rundown-next = Berikutnya ▸
rundown-stop = Berhenti
rundown-idle = Tidak berjalan
rundown-next-up = Berikutnya: { $name }
rundown-last-step = Last step
rundown-auto-advance = Advance automatically when a step's time runs out
rundown-empty = No steps yet.
rundown-add-step = + Langkah
rundown-new-step = New step
rundown-step-name = Step name
rundown-step-scene = Scene
rundown-stay = (stay on this scene)
rundown-hold = Hold seconds
rundown-seconds = s
rundown-jump = Jump to this step
rundown-move-up = Move up
rundown-move-down = Move down
rundown-remove = Remove step
automation-layer = Lapis
automation-layer-hint = Hanya aktif saat lapis ini aktif (kosong = semua). Lapis bersifat menetap: tombol lapis beralih dan tetap (API hotkey global OS tak mendukung lapis tahan-tekan).
automation-chord-hint = Tombol biasa (Ctrl+Shift+M) atau akor dua ketukan (Ctrl+K, 3). Tombol kedua hanya diklaim selama akor menunggu.
panel-title = Panel LAN & tally
panel-about = Serve a control page and a full-screen tally page to phones on your own network. Off by default; a password is required; it binds to this machine only unless you enable LAN. The page is built into the app — nothing is fetched from the internet, and it accepts only the same commands the app's own buttons do.
panel-enable = Sajikan panel
panel-port = Port
panel-lan = Allow other devices on my network (otherwise this machine only)
panel-password = Kata sandi
panel-show = Tampilkan
panel-hide = Sembunyikan
panel-qr-alt = QR code for the control panel
panel-tally-hint = Tally page (open it on a spare phone; add ?scene=NAME to watch one scene):
panel-off-hint = Enable the panel and set a password to get a link and QR code.
panel-save = Simpan
osc-title = Permukaan kontrol OSC
osc-about = TouchOSC-class controllers and lighting desks. Off by default; LAN-only, never the internet; it accepts only the same commands the app's own buttons do.
osc-enable = Dengarkan OSC
osc-addresses = /scene/switch "Live" · /transition · /record/start · /stream/start · /replay/save · /marker/add · /macro/run "Intro" · /mixer/vol "Mic" -6.0 · /mixer/mute "Mic" 1
ptz-title = Kamera PTZ
ptz-about = Pan, tilt and zoom cameras that speak VISCA over IP. LAN-only: the app talks to a camera only because you typed its address here — nothing is discovered. Hold a pad button to drive the head; releasing stops it.
ptz-camera = Kamera
ptz-none = (no cameras yet)
ptz-add-camera = + Camera
ptz-remove-camera = Remove camera
ptz-new-camera = New camera
ptz-camera-name = Camera name
ptz-host = Alamat
ptz-port = Porta
ptz-speed = Kecepatan
ptz-zoom = Zoom
ptz-zoom-in = Zoom in
ptz-zoom-out = Zoom out
ptz-move-up = Tilt up
ptz-move-down = Tilt down
ptz-move-left = Pan left
ptz-move-right = Pan right
ptz-move-upLeft = Up and left
ptz-move-upRight = Up and right
ptz-move-downLeft = Down and left
ptz-move-downRight = Down and right
ptz-move-stop = Stop
ptz-presets = Preset
ptz-preset-name = Preset name
ptz-slot = Slot
ptz-recall = Panggil
ptz-store = Simpan
ptz-add-preset = + Preset
ptz-new-preset = New preset
ptz-remove-preset = Remove preset
ptz-scene-recalls = Per-scene recall
ptz-scene-recalls-about = When a scene goes on program, recall the preset bound to it.
ptz-scene = Scene
ptz-add-recall = + Scene recall
ptz-remove-recall = Remove scene recall
midi-title = Permukaan kontrol MIDI
midi-about = Bind a pad, knob, or fader to a studio action. Press Learn, then touch the control. LED and motor-fader feedback mirrors what the studio is actually doing. No MIDI port is opened until you pick one, and a binding can only name a command the app's own buttons already use.
midi-input = Masukan
midi-output = Keluaran (umpan balik)
midi-none = (none)
midi-learn = Pelajari
midi-learning = Touch a control…
midi-empty = No bindings yet — pick an input, press Learn, and touch a pad.
midi-target = Aksi
midi-target-action = Action
midi-target-macro = Macro
midi-target-scene = Switch scene
midi-target-volume = Fader
midi-target-mute = Mute
midi-command = Command
midi-macro = Macro
midi-scene = Scene
midi-source = source name
midi-feedback = LED
midi-remove = Remove binding
panel-lan-warning = ⚠ Lalu lintas LAN tidak dienkripsi — kata sandi berada di URL lewat HTTP. Gunakan hanya pada jaringan tepercaya.
osc-lan-warning = ⚠ OSC tidak punya kata sandi — perangkat mana pun di jaringan bisa mengirim perintah ini. Gunakan mode LAN hanya pada jaringan tepercaya.

# System-stats HUD source (CAP-N14)
sources-badge-stats = Stat
sources-add-system-stats = Statistik Performa (HUD)
sources-stats-title = Tambahkan HUD performa
sources-stats-note = Menampilkan angka nyata hasil pengukuran studio di program untuk penonton — fps, CPU, memori, waktu render, frame yang hilang, dan bitrate langsung. Baris yang tampil, ukuran, dan warna ada di Properti sumber. Penggunaan GPU tidak ditampilkan karena tidak diukur.
sources-stats-add = Tambahkan HUD statistik
properties-stats-show-fps = Tampilkan FPS
properties-stats-show-cpu = Tampilkan CPU
properties-stats-show-memory = Tampilkan memori
properties-stats-show-render = Tampilkan waktu render
properties-stats-show-dropped = Tampilkan frame hilang
properties-stats-show-bitrate = Tampilkan bitrate
properties-stats-show-timecode = Tampilkan kode waktu (LTC)
properties-stats-size = Ukuran (px)
properties-stats-note = HUD menggambar label universal ringkas (FPS, CPU, MEM, RENDER, DROPPED, BITRATE) langsung ke program; saat tidak streaming, baris bitrate menampilkan “—”.

# Audio visualizer source (CAP-N15)
sources-badge-visualizer = Visualizer
sources-add-visualizer = Visualizer Audio
sources-visualizer-title = Tambahkan visualizer audio
sources-visualizer-style-label = Gaya
sources-visualizer-style-bars = Batang spektrum
sources-visualizer-style-scope = Osiloskop
sources-visualizer-style-vu = Meter VU
sources-visualizer-target-label = Mendengarkan
sources-visualizer-target-master = Mix master
sources-visualizer-target-track = Trek { $n }
sources-visualizer-note = Menggambar sinyal yang benar-benar dicampur (pasca-fader) — sumber yang dibisukan tampak datar, persis seperti terdengar. Ukuran, warna, jumlah batang, dan laju turun ada di Properti sumber.
sources-visualizer-classic = Warna klasik
sources-visualizer-add = Tambahkan visualizer
properties-vis-bands = Batang
properties-vis-decay = Laju turun (dB/s)
properties-vis-peak-hold = Penanda puncak
properties-vis-missing-source = (sumber hilang)

# Speedrun split timer source (CAP-N18)
sources-badge-splits = Splits
sources-add-split-timer = Timer Split Speedrun
sources-splits-title = Tambahkan timer split
sources-splits-file-label = Berkas .lss LiveSplit
sources-splits-comparison-label = Bandingkan dengan
sources-splits-comparison-pb = Rekor pribadi
sources-splits-comparison-best = Segmen terbaik
sources-splits-comparison-average = Rata-rata
sources-splits-note = Berkas diimpor hanya-baca — tidak pernah ditulis balik. Ikat tombol global Split / Undo / Skip / Reset di Pengaturan → Hotkey. Auto-splitter lewat memori proses sengaja tidak didukung.
sources-splits-add = Tambahkan timer split
properties-splits-size = Ukuran (px)
properties-splits-ahead = Unggul
properties-splits-behind = Tertinggal
properties-splits-gold = Emas
properties-splits-split = Split
properties-splits-undo = Urungkan
properties-splits-skip = Lewati
properties-splits-reset = Reset
properties-splits-note = Tombol-tombol ini mengendalikan timer langsung (hotkey global melakukan hal yang sama dari aplikasi mana pun). Run tidak pernah disimpan ke berkas .lss.
hotkeys-split-split = Timer split: mulai / split
hotkeys-split-undo = Timer split: urungkan split
hotkeys-split-skip = Timer split: lewati segmen
hotkeys-split-reset = Timer split: reset
hotkey-audit-action-split-split = Split (timer split)
hotkey-audit-action-split-undo = Urungkan split
hotkey-audit-action-split-skip = Lewati segmen
hotkey-audit-action-split-reset = Reset timer split
hotkey-audit-feature-split-timer = Timer split

# Media playlist source (CAP-N17)
sources-badge-playlist = Playlist
sources-add-playlist = Playlist Media (tanpa jeda)
sources-playlist-title = Tambahkan playlist media
sources-playlist-files-label = Berkas (satu per baris, diputar dari atas ke bawah)
sources-playlist-browse = Telusuri…
sources-playlist-loop = Ulangi
sources-playlist-shuffle = Acak (satu undian per mulai; pengulangan memakai urutan yang sama)
sources-playlist-hold-last = Tahan frame terakhir di akhir
sources-playlist-note = Memutar seluruh daftar terpangkas tanpa jeda lewat komponen ffmpeg berlabel (format wire saja — .frec dan gambar lewat Media/Slideshow). Item semuanya video atau semuanya audio, tak pernah campur. Pangkasan, titik cue, dan variabel «now playing» ada di Properti.
sources-playlist-add = Tambahkan playlist
properties-playlist-items = Item (atas ke bawah)
properties-playlist-up = Naikkan
properties-playlist-down = Turunkan
properties-playlist-remove = Hapus item
properties-playlist-in = Dari (dtk)
properties-playlist-out = Sampai (dtk)
properties-playlist-cues = Cue (dtk, dipisah koma)
properties-playlist-add-item = + Tambah item
properties-playlist-loop = Ulangi
properties-playlist-shuffle = Acak
properties-playlist-hold-last = Tahan frame terakhir
properties-playlist-hw = Dekode perangkat keras
properties-playlist-variable = Variabel «now playing» (kosong = mati)
properties-playlist-previous = ⏮ Sebelumnya
properties-playlist-next = ⏭ Berikutnya
properties-playlist-note = Tombol cue dan Berikutnya/Sebelumnya mengendalikan playlist yang SEDANG berjalan; perubahan item berlaku saat Terapkan (playlist dimulai ulang). Taruh {"{{"}yourVariable{"}}"} di sumber Teks untuk menampilkan item yang sedang diputar.
hotkeys-playlist-next = Playlist: item berikutnya
hotkeys-playlist-previous = Playlist: item sebelumnya
hotkey-audit-action-playlist-next = Playlist berikutnya
hotkey-audit-action-playlist-previous = Playlist sebelumnya
hotkey-audit-feature-playlist = Playlist

# Instant replay source (CAP-N10)
sources-badge-replay = Replay
sources-add-replay = Replay Instan
sources-replay-title = Tambahkan replay instan
sources-replay-seconds-label = Panjang roll (detik)
sources-replay-speed-label = Kecepatan
sources-replay-speed-full = 100% (dengan audio)
sources-replay-speed-half = Gerak lambat 50% (bisu)
sources-replay-speed-quarter = Gerak lambat 25% (bisu)
sources-replay-note = Tetap transparan sampai kamu roll. Aktifkan buffer replay (Kontrol) dan ikat tombol Roll — roll mengambil momen terakhir buffer, memutarnya ke program, lalu kembali transparan.
sources-replay-add = Tambahkan replay instan
properties-replay-roll = ⏵ Roll replay
properties-replay-note = Roll memotret buffer replay AKTIF menjadi klip dan memutarnya pada kecepatan terpilih — di-retime, tak pernah diinterpolasi. Gerak lambat sengaja bisu. Scrub dan jeda berfungsi selama pemutaran; di akhir sumber kembali transparan.
hotkeys-replay-roll = Replay instan: roll
hotkey-audit-action-replay-roll = Roll replay instan

# Input overlay source (CAP-N13)
sources-badge-input = Input
sources-add-input-overlay = Overlay input (tombol/gamepad)
sources-input-title = Tambahkan overlay input
sources-input-layout-label = Tata letak
sources-input-layout-wasd = WASD + mouse
sources-input-layout-keyboard = Keyboard ringkas + mouse
sources-input-layout-gamepad = Gamepad (dua stik)
sources-input-layout-fightstick = Fight stick
sources-input-color-label = Tombol
sources-input-accent-label = Ditekan
sources-input-privacy-note = Privasi: input hanya dibaca selama sumber ini tayang di sebuah scene, dan hanya tombol tetap dari tata letak yang dipantau — sekadar cek sesaat "apakah sedang ditekan?", tidak pernah hook. Tidak ada yang dicatat, disimpan, atau dikirim ke mana pun; teks yang diketik tidak pernah direkam.
sources-input-os-note = Status keyboard dan mouse saat ini hanya dibaca di Windows — sistem lain menggambar tombol dalam keadaan tidak ditekan (dikatakan jujur, tidak pernah dipalsukan). Gamepad berfungsi di mana saja lewat pustaka gilrs; kontroler pertama yang terhubung yang digambar, dan tanpa kontroler tata letak tetap tidak ditekan.
sources-input-add = Tambahkan overlay input

# Cursor highlight & click effects (CAP-N19)
filters-cursorfx-header = Efek kursor
filters-cursorfx-hint = Di Windows (yang menggambar kursornya sendiri) efek dilukis langsung ke dalam tangkapan, sehingga muncul di rekaman dan siaran. macOS dan Linux menggabungkan kursor di sisi sistem, jadi efek ini hanya untuk Windows. Perubahan berlaku seketika.
filters-cursorfx-halo = Halo kursor
filters-cursorfx-halo-color = Warna
filters-cursorfx-halo-radius = Radius (px)
filters-cursorfx-ripples = Riak klik
filters-cursorfx-left-color = Klik kiri
filters-cursorfx-right-color = Klik kanan
filters-cursorfx-keystrokes = Tampilan tombol
filters-cursorfx-keystrokes-hint = Menampilkan sekumpulan tombol tetap (huruf, angka, pengubah, panah) di dekat kursor selama ditekan. Tombol hanya dibaca saat fitur ini aktif, digambar langsung ke bingkai, dan tidak pernah disimpan atau dicatat.

# Title & scoreboard designer source (CAP-N16)
sources-badge-title = Judul
sources-add-title = Judul / Papan skor
sources-title-title = Tambah judul
sources-title-template-label = Mulai dari
sources-title-template-lower-third = Lower third (bilah + nama + subjudul)
sources-title-template-scoreboard = Papan skor (pelat + 4 sel)
sources-title-template-blank = Kanvas kosong
sources-title-width-label = Lebar kanvas
sources-title-height-label = Tinggi kanvas
sources-title-template-name = Nama
sources-title-template-subtitle = Jabatan
sources-title-template-home = TUAN RUMAH
sources-title-template-away = TAMU
sources-title-note = Judul berlapis (teks / gambar / kotak) dengan animasi masuk/keluar, dirakit secara lokal — tanpa sumber browser. Lapisan, ikatan berkas dan {"{{"}variabel{"}}"} serta kontrol langsung ada di Properti sumber.
sources-title-add = Tambah judul
properties-title-layers = Lapisan (digambar berurutan — baris berikut di atas)
properties-title-kind-text = Teks
properties-title-kind-image = Gambar
properties-title-kind-rect = Kotak
properties-title-x = X
properties-title-y = Y
properties-title-outline = Garis tepi (px)
properties-title-outline-color = Garis tepi
properties-title-shadow = Bayangan
properties-title-animation = Animasi masuk/keluar
properties-title-anim-none = Tidak ada (potong)
properties-title-anim-fade = Pudar
properties-title-anim-slide-left = Geser ke kiri
properties-title-anim-slide-up = Geser ke atas
properties-title-anim-wipe = Sapu
properties-title-duration = Durasi (ms)
properties-title-fire-in = ▶ Jalankan masuk
properties-title-fire-out = ◼ Jalankan keluar
properties-title-set-live = Set langsung
properties-title-set-live-note = Mendorong teks ini ke judul yang SEDANG TAYANG sekarang — tanpa Terapkan, tanpa mulai ulang
properties-title-up = Naikkan lapisan
properties-title-down = Turunkan lapisan
properties-title-remove = Hapus lapisan
properties-title-add-text = + Teks
properties-title-add-image = + Gambar
properties-title-add-rect = + Kotak
properties-title-note = Masuk/keluar dan "Set langsung" mengendalikan judul yang BERJALAN; ubahan lapisan berlaku saat Terapkan (judul mulai ulang dan masuk lagi). Sel teks bisa terikat ke berkas terpantau (sel CSV / nilai JSON / seluruh berkas) dan menyisipkan {"{{"}variabel{"}}"} — "Set langsung" menang atas keduanya.

# LAN ingest source (CAP-N11)
sources-badge-lan-ingest = LAN
sources-add-lan-ingest = Ingest LAN (pendengar SRT/RTMP)
sources-lan-title = Tambah pendengar ingest LAN
sources-lan-protocol-label = Protokol
sources-lan-protocol-srt = SRT (dapat dienkripsi — disarankan)
sources-lan-protocol-rtmp = RTMP (tanpa autentikasi)
sources-lan-port-label = Port (1024–65535)
sources-lan-passphrase-label = Frasa sandi (kosong = terbuka)
sources-lan-passphrase-hint = Frasa sandi SRT sepanjang 10–79 karakter; pengirim harus memakai yang sama.
sources-lan-open-warning = Tanpa frasa sandi: siapa pun di jaringan ini bisa mengisi sumber ini tanpa enkripsi. Setel satu kecuali jaringan hanya milikmu.
sources-lan-rtmp-warning = RTMP tidak punya autentikasi — siapa pun di jaringan ini bisa mengirim ke port ini. Pilih SRT dengan frasa sandi.
sources-lan-url-label = Arahkan aplikasi pengirim ke
sources-lan-qr-aria = Kode QR URL ingest
sources-lan-note = Hanya LAN: mendengarkan di alamat lokal mesin ini, hanya selama sumber ada, dan tidak pernah menyentuh internet — tidak ada yang keluar dari mesin sampai pengirim di jaringanmu mengirim lebih dulu. Dekode berjalan lewat komponen ffmpeg yang berlabel jelas. Kanvas menampilkan URL ini sampai pengirim tersambung.
sources-lan-add = Mulai mendengarkan
properties-lan-note = Menerapkan perubahan protokol, port, atau frasa sandi memulai ulang pendengar — pengirim harus tersambung lagi. Stream dipaskan ke kanvas 1920×1080.

# Freally Link source & output (CAP-N12)
sources-badge-link = Tautan
sources-add-freally-link = Freally Link (instans lain)
sources-link-title = Tambahkan Freally Link
sources-link-about = Menerima program instans Freally Capture lain — video dan audio master — lewat jaringan Anda sendiri. Aktifkan dulu "Keluaran Freally Link" di instans pengirim. v1 mengalirkan motion-JPEG lewat TCP: mantap di LAN kabel atau Wi-Fi bagus, jujur soal bandwidth di koneksi lemah.
sources-link-scan = Pindai LAN
sources-link-scanning = Memindai…
sources-link-none = Tidak ada keluaran Freally Link yang ditemukan. Aktifkan "Keluaran Freally Link" di instans lain (Kontrol → Panel LAN) atau ketik alamatnya di bawah.
sources-link-host = Alamat
sources-link-port = Port
sources-link-key = Kunci penyandingan
sources-link-key-hint = Kunci dari pengaturan "Keluaran Freally Link" pengirim — tanpanya pengirim tidak mengirim satu bingkai pun.
sources-link-add = Tambahkan tautan
properties-link-note = Saat tak terhubung, sumber menampilkan layar "menyambung" dan mencoba ulang sendiri dengan jeda yang bertambah — tidak pernah membeku di bingkai lama. Satu penerima per pengirim; pengirim yang sibuk dicoba ulang dengan sopan.
link-title = Keluaran Freally Link
link-about = Bagikan program instans ini — video dan audio master — dengan SATU Freally Capture lain di jaringan Anda sendiri; di sana ia muncul sebagai sumber "Freally Link" (streaming dua PC, monitor tambahan). Nonaktif secara bawaan; tidak ada yang mengumumkan atau mendengarkan sampai diaktifkan. v1 mengalirkan motion-JPEG + audio tanpa kompresi lewat TCP — dibuat untuk LAN kabel atau Wi-Fi bagus, tidak pernah untuk internet.
link-enable = Bagikan program di jaringan saya
link-name = Nama instans
link-key = Kunci penyandingan
link-key-hint = Minimal 8 karakter — penerima harus memasukkan kunci ini sebelum satu bingkai pun dikirim.
link-lan-warning = ⚠ Penerima harus menunjukkan kunci penyandingan sebelum apa pun dikirim, tetapi aliran itu sendiri tidak terenkripsi di v1 — gunakan hanya di jaringan yang Anda percaya.
link-serving = Penerima dapat menemukan instans ini lewat "Pindai LAN" atau menambahkannya manual di:
link-off-hint = Aktifkan berbagi untuk membuka port dan mengumumkan instans ini ke pemindaian LAN.

# In-app menu bar (OBS-style chrome)
menu-bar-label = Menu aplikasi
menu-file = Berkas
menu-edit = Edit
menu-view = Tampilan
menu-docks = Dok
menu-profile = Profil
menu-collection = Koleksi Scene
menu-tools = Alat
menu-help = Bantuan
menu-rename = Ubah nama
menu-remove = Hapus
menu-import = Impor
menu-export = Ekspor
menu-file-show-recordings = Tampilkan rekaman
menu-file-remux = Remux ke MP4…
menu-file-settings = Pengaturan…
menu-file-show-settings-folder = Tampilkan folder pengaturan
menu-file-exit = Keluar
menu-edit-undo = Urungkan
menu-edit-redo = Ulangi
menu-edit-history = Riwayat penyuntingan…
menu-edit-copy-transform = Salin transformasi
menu-edit-paste-transform = Tempel transformasi
menu-edit-copy-filters = Salin filter
menu-edit-paste-filters = Tempel filter
menu-edit-transform = Transformasi…
menu-edit-lock-preview = Kunci pratinjau
menu-view-fullscreen = Antarmuka layar penuh
menu-stats-dock = Dok statistik
menu-view-multiview = Monitor multiview…
menu-view-projectors = Proyektor…
menu-view-source-health = Kesehatan sumber…
menu-view-still = Ambil bingkai
menu-docks-browser = Dok peramban…
menu-docks-lock = Kunci dok
menu-docks-reset = Atur ulang tata letak dok
menu-profile-manage = Kelola profil…
menu-collection-manage = Kelola koleksi scene…
menu-collection-import-obs = Impor dari OBS…
menu-collection-missing = Periksa berkas yang hilang…
menu-collection-clear = Hapus Riwayat…
menu-collection-clear-confirm = Hapus permanen koleksi scene ini beserta filenya? { $names } — koleksi aktif "{ $active }" tetap disimpan. Tindakan ini tidak dapat dibatalkan.
menu-tools-wizard = Jalankan wizard penyiapan
menu-tools-wizard-title = Wizard penyiapan berjalan saat peluncuran pertama; belum ada cara menjalankannya lagi.
menu-tools-automation = Aturan otomasi & makro…
menu-tools-rundown = Tampilkan rundown…
menu-tools-hotkeys = Peta hotkey…
menu-tools-av-sync = Kalibrasi sinkron A/V…
menu-tools-scripts = Skrip Lua…
menu-tools-components = Komponen…
menu-tools-midi = Kontrol MIDI…
menu-tools-ptz = Kamera PTZ…
menu-tools-remote = API kontrol jarak jauh…
menu-tools-panel = Panel LAN & tally…
menu-help-portal = Portal bantuan
menu-help-website = Kunjungi situs web
menu-help-discord = Gabung server Discord
menu-help-bug = Laporkan bug…
menu-help-updates = Periksa pembaruan…
menu-help-whats-new = Yang baru
menu-help-about = Tentang…

# --- OBS-style Settings modal (obs-chrome): sidebar categories, OK/Cancel/Apply, hotkey pool, meter colors ---
settings-categories = Kategori pengaturan
settings-cat-general = Umum
settings-cat-appearance = Tampilan
settings-cat-streaming = Streaming
settings-cat-output = Output
settings-cat-replay = Replay
settings-cat-hotkeys = Hotkey
settings-cat-network = Jaringan
settings-cat-accessibility = Aksesibilitas
settings-cat-about = Tentang
settings-ok = OK
settings-cancel = Batal
settings-apply = Terapkan
settings-save = Simpan
settings-loading = Memuat pengaturan…
settings-hotkeys-filter = Filter hotkey
settings-hotkeys-filter-placeholder = Ketik untuk memfilter aksi atau tombol…
settings-hotkeys-no-match = Tidak ada hotkey yang cocok dengan “{ $query }”.
settings-hotkey-none = Tidak ada
settings-hotkey-group-ctrl = Ctrl + tombol
settings-hotkey-group-ctrl-shift = Ctrl + Shift + tombol
settings-hotkey-group-ctrl-alt = Ctrl + Alt + tombol
settings-hotkey-group-function = Tombol fungsi
settings-hotkey-group-numpad = Numpad
settings-panic-section = Slate panik
settings-meter-section = Meter level mixer
settings-meter-note = Warna yang dilalui meter level Mixer Audio, dari pelan hingga clipping. Preset aman buta warna memakai gradasi biru → oranye yang tetap terbaca dengan defisiensi merah-hijau.
settings-meter-preset = Warna meter
settings-meter-preset-default = Hijau / kuning / merah
settings-meter-preset-colorblind = Aman buta warna (biru / oranye)
settings-meter-preset-custom = Kustom
settings-meter-low = Normal
settings-meter-mid = Keras
settings-meter-high = Clipping
settings-meter-preview = Pratinjau

# --- CAP-N: What's New, blur/pixelate/freeze filters, 3D transform, clone, Downstream Keyers ---
whats-new-title = Yang Baru
whats-new-loading = Memuat catatan rilis…
whats-new-version = Yang baru di versi { $version }
whats-new-empty = Tidak ada catatan rilis untuk versi ini.
filters-name-directional-blur = Buram Terarah
filters-name-radial-blur = Buram Radial
filters-name-zoom-blur = Buram Zoom
filters-name-pixelate = Piksel
filters-angle = Sudut (°)
filters-center-x = Pusat X
filters-center-y = Pusat Y
filters-block-size = Ukuran blok (px)
filters-name-freeze = Bekukan
filters-freeze-hint = Saat aktif, sumber ini menahan bingkai terakhirnya — program, pratinjau, rekaman, dan streaming semuanya membeku bersamaan. Alihkan filter ini untuk membekukan atau mencairkan.
transform-3d = Kemiringan 3D
transform-rotation-x = Kemiringan X (°)
transform-rotation-y = Kemiringan Y (°)
transform-perspective = Perspektif
transform-reveal = Tampilkan/sembunyikan
transform-reveal-ms = Fade-in (ms)
sources-clone-title = Klon (umpan sama, filter sendiri)
sources-clone-item = Klon { $name }
menu-tools-downstream = Downstream Keyer…
menu-tools-transition-rules = Aturan Transisi…
dsk-title = Downstream Keyer
dsk-hint = Overlay yang dikomposit pada keluaran program — di atas setiap adegan, dan tetap ada saat kamu berganti adegan (logo, lencana LANGSUNG, lower-third). Bagian atas daftar tampil paling depan.
dsk-empty = Belum ada keyer — tambahkan sumber untuk menampilkannya di setiap adegan.
dsk-enable = Aktifkan keyer ini
dsk-move-up = Naikkan (paling atas)
dsk-move-down = Turunkan
dsk-remove = Hapus keyer
dsk-opacity = Opasitas
dsk-x = X (px)
dsk-y = Y (px)
dsk-scale = Skala
dsk-add = + Tambah keyer
transition-rules-title = Aturan transisi
transition-rules-hint = Beri sepasang scene transisinya sendiri. Saat Anda beralih dari scene pertama ke kedua, jenis dan durasi ini dipakai alih-alih default (aturan Stinger/Gambar tetap memakai berkas yang diatur di kontrol transisi).
transition-rules-empty = Belum ada aturan — setiap pasangan scene memakai transisi default.
transition-rules-from = Dari
transition-rules-to = Ke
transition-rules-kind = Transisi
transition-rules-duration = Durasi (ms)
transition-rules-add = Tambah aturan
transition-rules-remove = Hapus aturan

# --- Telestrator (CAP-N57) ---
telestrator-group = Telestrator
telestrator-draw = Gambar
telestrator-tool-pen = Pena
telestrator-tool-highlight = Stabilo
telestrator-tool-arrow = Panah
telestrator-tool-ellipse = Elips
telestrator-color = Warna
telestrator-width = Ketebalan
telestrator-whiteboard = Mode papan tulis
telestrator-persist = Simpan
telestrator-fade = Pudar
telestrator-undo = Urungkan tanda terakhir
telestrator-clear = Hapus tanda
hotkeys-telestrator-clear = Telestrator: hapus tanda

# --- Teleprompter (CAP-N58) ---
teleprompter-title = Teleprompter
teleprompter-loading = Memuat…
teleprompter-empty = Belum ada naskah — tambahkan di panel teleprompter.
teleprompter-script = Naskah
teleprompter-script-placeholder = Ketik atau tempel naskah Anda…
teleprompter-top = Awal
teleprompter-slower = Lebih lambat
teleprompter-play = Putar
teleprompter-pause = Jeda
teleprompter-faster = Lebih cepat
teleprompter-step-back = Mundur
teleprompter-step-forward = Maju
teleprompter-est-time = Waktu baca
teleprompter-caesura-hint = Ketik -- untuk jeda
teleprompter-caesura-pause = Jeda — Ketik -- untuk jeda
teleprompter-countdown = Mulai hitung mundur
teleprompter-countdown-secs = Hitung mundur (detik)
teleprompter-speed = Kecepatan (karakter/dtk)
teleprompter-speed-bpm = Kecepatan (BPM)
teleprompter-bpm-mode = Mode BPM (menyanyi)
teleprompter-font = Ukuran font
teleprompter-mirror = Cermin (kaca)
teleprompter-open-projector = Buka proyektor
teleprompter-preview = Pratinjau
teleprompter-remote-hint = Kontrol gulir dari pintasan, MIDI, atau panel LAN saat ini ditutup.
teleprompter-read-aloud = Bacakan dengan sintesis ucapan bawaan OS
menu-tools-teleprompter = Teleprompter
hotkeys-teleprompter-toggle = Teleprompter: putar / jeda

# --- Remote guests: green room / cues / QoS / auto-grid (CAP-N54–N56, N59) ---
remote-hosting-count = Menjadi host { $count } tamu
remote-green-room-default = Ruang tunggu
remote-green-room-default-title = Tamu baru menunggu di ruang tunggu sampai Anda menempatkannya
remote-auto-grid = Grid otomatis
remote-auto-grid-title = Menjaga tamu dalam grid saat mereka bergabung dan keluar
remote-arrange-grid = Atur grid
remote-arrange-grid-title = Atur ulang tamu yang tayang ke dalam grid sekarang
remote-green-room-monitor = Pratinjau ruang tunggu
remote-tech-cam-ok = Kamera ✓
remote-tech-cam-no = Tanpa kamera
remote-tech-mic-ok = Mik ✓
remote-tech-mic-no = Tanpa mik
remote-seat-on-air = Tayangkan
remote-cues-label = Isyarat
remote-cue = Isyarat
remote-cue-thirty = 30 detik
remote-cue-wrap = Akhiri
remote-cue-next = Anda berikutnya
remote-cue-speak = Bicara lebih keras
remote-qos-good = Koneksi bagus
remote-qos-fair = Koneksi cukup
remote-qos-poor = Koneksi buruk
remote-green-room-guest = Anda di ruang tunggu — host akan menayangkan Anda sebentar lagi.

# --- Hotkey audit — Phase 7 actions ---
hotkey-audit-action-telestrator-clear = Telestrator: hapus tanda
hotkey-audit-action-teleprompter-toggle = Teleprompter: putar / jeda
hotkey-audit-feature-telestrator = Telestrator
hotkey-audit-feature-teleprompter = Teleprompter

# V1-C — Starting Soon countdown slate
sources-add-starting-soon = Segera Dimulai…
sources-starting-soon-title = Segera Dimulai
sources-starting-soon-default = Segera Dimulai
sources-starting-soon-message = Pesan
sources-starting-soon-minutes = Menit
sources-starting-soon-hours = Jam
sources-starting-soon-start-at = Mulai pukul
sources-starting-soon-music = Musik latar…
sources-starting-soon-music-name = Musik Latar
sources-starting-soon-background = Latar belakang
sources-starting-soon-note = Hitung mundur layar penuh yang berkedip merah dan berhenti di nol — hapus dan beralih ke adegan live Anda secara manual saat siap.
sources-starting-soon-add = Tambah
sources-slate-solid = Warna solid
sources-slate-gradient = Gradien
sources-slate-transparent = Transparan
sources-slate-image = Gambar
sources-slate-file = Gambar / Video / GIF
sources-slate-browse = Telusuri…
sources-starting-soon-choose-image = Pilih gambar…
sources-slate-media-note = Gambar diam disematkan di sini. Untuk latar video atau GIF berulang, pilih 'Transparan' dan atur Backdrop scene (🖼 di bilah Scenes) — hitung mundur berada di atas.
properties-timer-slate = Slate 'Segera Dimulai'
properties-timer-slate-off = Nonaktif (teks sebaris)
properties-timer-message = Pesan
properties-timer-slate-color = Warna slate
properties-timer-slate-from = Dari
properties-timer-slate-to = Ke
properties-timer-slate-note = Transparan membuat gambar, video, atau latar adegan di bawah slate terlihat.

# V1-D: Social & channels bar source
sources-badge-social = Social
sources-add-social-bar = Social & Channels Bar
sources-social-title = Add a Social Bar
sources-social-add = Add social bar
sources-social-default-header = Follow me
sources-social-header = Header (blank = none)
sources-social-header-placeholder = Follow me
sources-social-size = Size (px)
sources-social-text-color = Text
sources-social-bg-color = Panel
sources-social-opacity = Panel opacity
sources-social-font = Font family (blank = default)
sources-social-font-placeholder = e.g. Inter, Arial
sources-social-accounts = Accounts (one row each — blank handles are skipped)
sources-social-empty = No accounts yet — add one below.
sources-social-platform = Platform
sources-social-custom = Custom
sources-social-handle = Handle
sources-social-handle-placeholder = @yourhandle
sources-social-custom-label = Label (e.g. Website)
sources-social-custom-color = Colour
sources-social-add-row = + Account
sources-social-up = Move account up
sources-social-down = Move account down
sources-social-remove = Remove account
sources-social-note = A generated panel drawn locally — no logos are fetched or embedded (a coloured badge marks each platform), nothing is read off disk, and nothing touches the network. Rows with a blank handle are skipped.

# CAP-N77: Browser source
sources-badge-browser = Peramban
sources-add-browser = Peramban (halaman web)
sources-browser-title = Tambahkan sumber Peramban
sources-browser-add = Tambahkan sumber peramban
sources-browser-url = URL halaman (http:// atau https://)
sources-browser-url-invalid = Masukkan URL http:// atau https:// — berkas lokal diputar lewat sumber Media atau Gambar.
sources-browser-width = Lebar (px)
sources-browser-height = Tinggi (px)
sources-browser-fps = FPS
sources-browser-transparent = Latar halaman transparan (alfa ikut terbawa)
sources-browser-note = Merender halaman http/https di luar layar lewat komponen runtime peramban sesuai permintaan — tidak pernah dibundel, tidak pernah di dalam proses. Berkas lokal diputar lewat Media/Gambar.
sources-browser-component-missing = Membutuhkan komponen Browser Runtime — pasang dari Alat → Komponen.
sources-browser-component-unsupported = CEF tidak menerbitkan build Browser Runtime untuk platform ini, jadi sumber ini tidak dapat dirender di sini.
sources-browser-component-installing = Memasang komponen Browser Runtime… sumber ini akan dirender setelah selesai.
sources-browser-component-error = Komponen Browser Runtime tidak dapat dipasang: { $message }

# Shown when a dialog or dock hits a render error (ErrorBoundary).
panel-error-title = Panel ini berhenti
panel-error-hint = Perekaman dan streaming tidak terpengaruh. Tutup lalu buka lagi.

# Settings ▸ Accessibility (2026-12-05)
settings-accessibility-hint = Warna yang membawa makna diwarnai ulang untuk mode yang Anda pilih; setiap makna juga punya kata atau tanda.
settings-color-vision = Penglihatan warna
settings-color-vision-none = Standar
settings-color-vision-red-green = Merah-hijau
settings-color-vision-blue-yellow = Biru-kuning
settings-color-vision-mono = Monokrom
settings-contrast = Kontras
settings-contrast-system = Ikuti sistem
settings-contrast-normal = Normal
settings-contrast-high = Tinggi
settings-motion = Gerakan
settings-motion-system = Ikuti sistem
settings-motion-on = Dikurangi
settings-motion-off = Penuh
settings-text-size = Ukuran teks
