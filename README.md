# TestFly for OpenIDEA

[TestFly](https://testfly.dev) test otomasyonu için OpenIDEA eklentisi: **TestFly Mobile Inspector**
(mobilecli üzerinden iOS/Android ekran ve UI ağacı denetimi), **Devices** görünümü, TestFly dosya
şablonları, Java snippet'leri, ajan becerisi (agent skill) ve TestFly Maven/Gradle çalıştırma
hedefleri. Apache-2.0; bkz. `LICENSE`.

- **Kimlik:** `hakanngul.testfly`
- **Plugin API:** `^1.24` (OpenIDEA **v0.1.61+**)
- **Kategoriler:** `frameworks`, `tools`
- **Web arayüzü:** [TestFly Inspector VS Code eklentisi](https://github.com/hakanngul/testfly/tree/main/extensions/vscode-mobile-inspector)
  ve [IntelliJ eklentisi](https://github.com/hakanngul/testfly/tree/main/extensions/intellij-mobile-inspector)
  ile aynı sayfa; bu depoda OpenIDEA web görünümüne uyarlanmıştır (`web/`).

## Özellikler

### TestFly Inspector (sağ kenar çubuğu › **TestFly Inspector**)

[Appium Inspector](https://appium.io/docs/en/latest/ecosystem/tools/appium-inspector/) tarzı mobil
denetleyici; [mobilecli](https://github.com/mobile-next/mobilecli) JSON-RPC sunucusuyla konuşur:

- **Ekran** görüntüsü (gerçek cihaz / emülatör / simülatör) ve öğe üzerine gelince vurgulama
- **UI Tree**: mobilecli `@eN` referanslı ağaç, **Snapshot** (metin ağacı) sekmesi, **Record** sekmesi
- Seçilen öğenin tüm öznitelikleri, sınır kutusu (bounds) ve durum bayrakları (enabled, selected,
  checked, focused…)
- **TestFly selector** önerileri: eşleşme sayısına göre sıralı (`id`, `role + name`, `label`,
  `placeholder`, `text`, `xpath`, `accessibility`…) ve tıklayınca kopyalanabilir; **Page Object
  Field** olarak `@MobileFind(android = "…", ios = "…")` alanına hazır
- Appium tarzı **finder** (TestFly selector, id, accessibility id, XPath, class name, text, contains)
  ve eşleşmeler arasında gezinme
- **Inspect / Tap / Record** modları; ekranda tıkla, basılı tut, yaz, sürükle; **Back / Home** ve
  yönlü kaydırma düğmeleri; **Type** ile seçili alana metin gönderme
- **Live**: birkaç saniyede bir ekranı yeniden okur (2/3/5/10 sn); **Bounds** ile tüm öğe sınırlarını çizer
- **Server** düğmesi: mobilecli sunucusunu durdurur/başlatır (yerel sunucu yoksa ayara göre kendisi başlatır)
- Kısayollar: `R`, `I`, `T`, `E`, `L`, `/`, `Esc`

### Devices görünümü (aynı araç penceresinde ikinci sekme)

- mobilecli'nin bildiği **tüm** cihazlar (çevrimdışı emülatör/simülatörler dahil)
- Çift tıklama (veya **Enter**): cihazı Inspector'da seçer ve açar
- Sağ tık menüsü: **TestFly: Boot Device** / **TestFly: Shut Down Device** (emülatör/simülatör)
- **Refresh** ve **Start Server** düğmeleri; durum çubuğunda mobilecli sürümü ve cihaz sayısı

### TestFly şablonları ve snippet'leri

**File › New › File…** menüsünde:

| Şablon | Ne üretir |
| --- | --- |
| TestFly test (TestNG) | `BaseTest` + `open`, `getByLabel`, `getByRole`, `assertThatPage()` |
| TestFly test (JUnit 5) | `BaseJUnit5Test` + `@Tag` / `@DisplayName` |
| TestFly Cucumber runner | `BaseCucumberTest` + `@CucumberOptions` + paralel `scenarios()` |
| TestFly Cucumber steps | `BaseCucumberSteps` + `@Given/@When/@Then` |
| TestFly API test (TestNG) | `BaseApiTest` + `ApiClient` GET/POST örnekleri |
| TestFly mobile page object | `MobilePage` + `@MobileFind` alanları + `expect(...)` |
| TestFly mobile test (TestNG) | `BaseMobileTest` + `@MobileFind` + `step(...)` |
| TestFly configuration | `testfly.yml` başlangıç yapılandırması |

Java için **live template** snippet'leri (`tfo`, `tfact`, `tfsat`, `tfviol`, `tfap`, `tfat`, `tfrole`,
`tftestid`, `tflabel`, `tftext`, `tfmf`, `tfexpect`, `tfscreen`, `tfget`, `tfpost`, `tfstep`…):
`Ctrl+Space` ile önerilir, `Tab` ile açılır.

### Ajan becerisi (Agent skill)

`skills/testfly/SKILL.md`: OpenIDEA'daki kodlama ajanlarına TestFly API'sini (web, API, Cucumber,
mobile), `testfly.yml` ayarlarını ve Mobile Inspector kullanımını öğretir; TestFly testi yazarken
doğru sınıf ve locator'ları kullanmalarını sağlar.

### Çalıştırma

`testfly.yml` içeren projelerde **TestFly tests (Maven)** ve **TestFly tests (Gradle)** çalıştırma
hedefleri listelenir (`mvn test` / `gradle test`).

## Gereksinimler

- OpenIDEA v0.1.61 veya üstü (plugin API 1.24).
- Inspector ve Devices için [mobilecli](https://github.com/mobile-next/mobilecli) **1.0.20+**
  (`npm install -g mobilecli`) ve açık bir cihaz / emülatör / simülatör.
  - iOS'ta her cihaz için bir kez: `mobilecli agent install --device <udid>`.
  - Android emülatörü: `mobilecli device boot --device <avd-adı>` ya da Devices görünümünden **Boot**.
- TestFly şablon/snippet/skill ve çalıştırma hedefleri için ek araç gerekmez; testleri koşmak için
  projede `io.github.hakanngul:testfly` bağımlılığı ve `PATH`'te `mvn` / `gradle` olmalıdır.

## Hızlı başlangıç

1. Eklentiyi kurun, izinleri onaylayın (aşağıdaki tabloya bakın).
2. Bir cihaz bağlayın veya emülatör/simülatör başlatın.
3. Sağ kenar çubuğunda **TestFly Inspector**'ı açın (veya **Tools › TestFly: Open Mobile Inspector**).
   Geniş çalışmak için **Tools › TestFly: Open Mobile Inspector in Editor Tab** ile aynı sayfayı
   editör sekmesinde açabilirsiniz. Tek çevrimiçi cihaz otomatik seçilir; değilse cihaz listesinden seçin.
4. Ekranda veya ağaçta bir öğeye tıklayın; sağ paneldeki **TestFly selectors** ya da **Page Object
   Field** satırındaki kopyala düğmesiyle `@MobileFind` alanını sayfa sınıfınıza yapıştırın.
5. Yeni test için **File › New › File…** → *TestFly …* şablonlarından birini seçin.

### Kurulum

- **Paket dosyası:** **Settings › Plugins** › dişli menüsü › **Install Plugin from Package File…** →
  `dist/hakanngul.testfly-0.1.3-unsigned.oiplugin` (geliştirme) veya release'teki imzalı paket.
- **Bağlı klasör (geliştirici döngüsü):** `openidea-plugin link .` → Settings › Plugins › onayla; her
  `openidea-plugin build` sonrası **Reload from Disk**.
- **Marketplace:** yayınlandıktan sonra Settings › Plugins › Available içinden `TestFly` ya da
  `hakanngul` aranır.

### İzinler

| İzin | Tür | Ne için | Verilmezse |
| --- | --- | --- | --- |
| `net:localhost`, `net:127.0.0.1` | isteğe bağlı (orta risk) | Yerel mobilecli JSON-RPC sunucusu (`http://localhost:12000`) ile Inspector konuşması | Inspector ekran/öğe/cihaz okuyamaz |
| `net:setting:serverUrl` | isteğe bağlı (orta risk) | Ayarlardaki **mobilecli server URL** değerine (başka host) erişim; ayarı uygularken onay istenir | Yalnızca yerel sunucu kullanılır |
| `process:mobilecli` | isteğe bağlı (yüksek risk) | **Server** düğmesi ve Devices görünümünden `mobilecli server start` başlatma/durdurma | Sunucuyu kendiniz başlatırsınız: `mobilecli server start` |
| `clipboard` | isteğe bağlı (orta risk) | Seçici / `@MobileFind` / kayıtlı adımları kopyalama | Kopyalama düğmeleri çalışmaz |
| `process:mvn`, `process:gradle` | isteğe bağlı (yüksek risk) | `testfly.yml` projelerinde `mvn test` / `gradle test` çalıştırma hedefleri (çalıştırma türünden türetilir) | Editör ve Inspector özellikleri çalışır; çalıştırma hedefi görünmez |

Eklentinin **zorunlu izni yoktur**; izinler reddedilirse ilgili bölümler açıklayıcı bir mesajla devre
dışı kalır.

### Ayarlar (Settings › Plugins › TestFly for OpenIDEA)

| Ayar | Varsayılan | Açıklama |
| --- | --- | --- |
| `serverUrl` | `http://localhost:12000` | mobilecli JSON-RPC sunucu adresi (`POST <url>/rpc`). Değiştirince yeni host için izin sorulur. |
| `autoStart` | `true` | Yerel mobilecli sunucusu yanıt vermezse `mobilecli server start --listen localhost:<port>` çalıştırılır. |
| `autoRefreshAfterAction` | `true` | Tap, uzun basma, kaydırma, metin ve düğme eylemlerinden sonra ekran yeniden okunur. |

`mobilecli` çalıştırılabilir dosyası `PATH`'te yoksa **Settings › Plugins** içinde `process:mobilecli`
izninin yanındaki **Change…** ile farklı bir executable seçilebilir.

## Sorun giderme

### Android: "ADB server didn't ACK" / "agent unreachable on port 61755"

Inspector'da Android eylemleri (ör. **Back / Home**, tap) şu hatayı veriyorsa:

```
AndroidDevice: failed to ...: agent unreachable on port 61755 ... restart failed: push .dex ...
adb push ...: * daemon not running; starting now at tcp:5037 ADB server didn't ACK ...
adb: error: failed to get feature set: cannot connect to daemon: exit status 1
```

Sorun eklentide veya USB'de değil: macOS'ta kurulu **adb 37.x** (`platform-tools`) sunucusu
başlarken Rust mDNS zero-config thread'inde çöküyor (SIGABRT). `libusb: ... max packet size ... 512`
satırı normal logdur; `stepWithCompactEncoding` satırı libusb değil, çöken adb'nin `libunwind`
backtrace'idir. adb daemon'u ölünce mobilecli'nin `adb forward` portu (61755) düşer ve cihazdaki
ajan yeniden başlatılamaz.

Çözüm: adb daemon'ını mDNS thread'i olmadan başlatın:

```bash
ADB_MDNS=0 adb start-server
ADB_MDNS=0 adb devices
```

- Eklentinin **Server** düğmesiyle başlattığı mobilecli sunucusu `ADB_MDNS=0` ile çalışır
  (0.1.3+); sunucuyu terminalden başlatıyorsanız `ADB_MDNS=0 mobilecli server start` kullanın
  ya da `ADB_MDNS=0` değişkenini kabuk profilinize (`~/.zshrc`) ekleyip OpenIDEA'yı yeniden
  başlatın.
- Hata mesajının sonundaki ipucu da aynı komutu önerir; uzun adb sunucu logu kısaltılır.
- Kalıcı çözüm: `platform-tools`/adb güncellemesi geldiğinde yükseltmek ya da adb hatasını
  upstream'e bildirmek.

### Inspector'da araç penceresi çok dar

Sağ panelde çalışmak için paneli genişletin veya **Tools › TestFly: Open Mobile Inspector in
Editor Tab** ile Inspector'ı geniş bir editör sekmesinde açın (sürüm 0.1.2+).

## Geliştirme

```bash
cargo test                 # birim testleri (MockHost ile sahte mobilecli JSON-RPC sunucusu dahil)
openidea-plugin build      # wasm32-wasip2 derle + dist/plugin.wasm + doğrula
openidea-plugin check      # paketi IDE'nin kuracağı gibi doğrula
openidea-plugin link .     # klasörü IDE'ye bağla (Reload from Disk)
```

- `src/mobilecli.rs` — mobilecli JSON-RPC istemcisi (`host::fetch`)
- `src/controller.rs` — Inspector sayfasının mesaj denetleyicisi (IntelliJ eklentisindeki
  `InspectorController`'ın OpenIDEA karşılığı) + Devices/komut işlemleri
- `src/lib.rs` — eklenti girişi, komutlar, görünümler, testler
- `web/` — Inspector sayfası: `body.html`, `inspector.css`, `inspector.js`, `selectors.js` (TestFly
  VS Code eklentisinden, Apache-2.0) + OpenIDEA köprüsü `bridge.js`, tema eşlemesi `openidea-theme.css`
- `templates/`, `snippets/`, `skills/` — dosya şablonları, Java live template'leri, ajan becerisi

## Bağlantılar

- TestFly: <https://testfly.dev> · Dokümanlar: <https://testfly.dev/docs>
- TestFly Mobile Inspector (doküman): <https://testfly.dev/docs/mobile/inspector>
- mobilecli: <https://github.com/mobile-next/mobilecli>
- TestFly deposu (eklentiler dahil): <https://github.com/hakanngul/testfly>
