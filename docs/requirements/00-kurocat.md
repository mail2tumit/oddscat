<!doctype html>
<html lang="th">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>KuroCat Project Story</title>
<style>
  :root {
    --bg: #fbfaf7;
    --fg: #1d1d1f;
    --muted: #5c5c66;
    --line: #e3e0d9;
    --accent: #b4632a;
    --card: #ffffff;
  }
  @media (prefers-color-scheme: dark) {
    :root {
      --bg: #14141a;
      --fg: #ececef;
      --muted: #9a9aa6;
      --line: #2e2e38;
      --accent: #e79a5f;
      --card: #1b1b23;
    }
  }
  * { box-sizing: border-box; }
  body {
    margin: 0;
    background: var(--bg);
    color: var(--fg);
    font: 16px/1.7 -apple-system, "Segoe UI", "Noto Sans Thai", sans-serif;
    padding: 3rem 1rem 5rem;
  }
  main { max-width: 46rem; margin: 0 auto; }
  h1 { font-size: 1.9rem; line-height: 1.3; margin: 0 0 .25rem; letter-spacing: -.01em; }
  .sub { color: var(--muted); margin: 0 0 2.5rem; font-size: .95rem; }
  h2 { font-size: 1.05rem; text-transform: uppercase; letter-spacing: .08em;
       color: var(--accent); margin: 2.5rem 0 .75rem; font-weight: 600; }
  p, li { max-width: 42rem; }
  ul { padding-left: 1.2rem; }
  li { margin: .3rem 0; }
  code { background: var(--line); padding: .1em .35em; border-radius: 4px; font-size: .88em; }
  .lead { font-size: 1.1rem; }
  .cards { display: grid; gap: .75rem; grid-template-columns: repeat(auto-fit, minmax(15rem, 1fr)); margin: 1rem 0; }
  .card { background: var(--card); border: 1px solid var(--line); border-radius: 10px; padding: .85rem 1rem; }
  .card h3 { margin: 0 0 .3rem; font-size: .95rem; }
  .card p { margin: 0; color: var(--muted); font-size: .9rem; }
  .done { border-left: 3px solid var(--accent); padding-left: 1rem; color: var(--muted); }
  footer { margin-top: 3.5rem; padding-top: 1rem; border-top: 1px solid var(--line);
           color: var(--muted); font-size: .82rem; }
</style>
</head>
<body>
<main>

  <h1>KuroCat — แมวเดสก์ท็อปที่เขียนด้วยโค้ดเนทีฟ</h1>
  <p class="sub">สรุปโปรเจกต์จาก github.com/chanke17/KuroCat · MIT License</p>

  <p class="lead">
    Bongo Cat (เจ้าแมวตีกลองที่ขยับมือตามการพิมพ์) เป็นแอปยอดนิยมบน GitHub
    แต่สร้างด้วย Electron — กิน RAM และ CPU พอสมควร
    KuroCat เกิดมาเพื่อตอบคำถามเดียว: ทำแอปแมวแบบเดียวกัน
    แต่เขียนด้วย native code ล้วน ให้เบาเท่าโปรแกรมพื้นเมืองจริง ๆ
  </p>

  <h2>ผลลัพธ์ที่ได้</h2>
  <ul>
    <li>แอปขนาดเล็กประมาณ <strong>802 KB</strong> (ก่อนบีบอัด)</li>
    <li>รองรับ <strong>macOS / Windows / Linux (รวม UOS)</strong></li>
    <li>จับคีย์บอร์ด–เมาส์ "ระดับฮาร์ดแวร์" (NKRO) — ทำงานได้แม้อยู่ในเกม DirectX/Vulkan</li>
  </ul>

  <h2>เทคสแต็ก</h2>
  <p>ไม่ใช้ cross-platform framework — เขียนแยกตาม OS เพื่อแลกกับ footprint ต่ำสุด</p>
  <div class="cards">
    <div class="card">
      <h3>macOS</h3>
      <p>Swift · CoreGraphics · IOHIDManager</p>
    </div>
    <div class="card">
      <h3>Windows</h3>
      <p>C++17 · GDI+ · Raw Input</p>
    </div>
    <div class="card">
      <h3>Linux / UOS</h3>
      <p>C++17 · GTK3/Cairo · XInput2 / evdev</p>
    </div>
  </div>

  <h2>ลูกเล่นที่น่าสนใจ</h2>
  <ul>
    <li><strong>2.5D จริง</strong> — หัว หู ตา หนวด หมุนตามตำแหน่งเมาส์</li>
    <li>โหมด "ล่าสัตว์" เมื่อผู้ใช้เงียบ</li>
    <li>Easter egg จากปุ่ม 3/4 คลิก — ยกเท้า, กดหาง</li>
    <li>สกินออนไลน์ + <strong>MCP Server</strong> ให้ AI สร้างสกินได้</li>
    <li>OBS overlay (chroma key) และสถิติ KPM</li>
  </ul>

  <h2>สถาปัตยกรรม</h2>
  <ul>
    <li><code>Sources/</code>, <code>windows/</code>, <code>linux/</code> — แยกโค้ดต่อแพลตฟอร์ม</li>
    <li><code>mcp/</code> — Node.js แบบ zero-dependency</li>
    <li><code>docs/skin-format.md</code> — ฟอร์แมตสกินกลาง</li>
    <li>CI/CD ผ่าน <code>.github/workflows/build.yml</code>, เซ็นโค้ดด้วย SignPath.io</li>
  </ul>

  <h2>การติดตั้ง</h2>
  <ul>
    <li><strong>macOS</strong> — ดาวน์โหลด <code>.zip</code> ลากเข้า Applications, อนุญาต Input Monitoring</li>
    <li><strong>Windows</strong> — รัน <code>.exe</code> เดี่ยว ไม่ต้องติดตั้ง</li>
    <li><strong>Linux</strong> — <code>tar.gz</code> + <code>install.sh</code> (ไม่ต้อง sudo) หรือ <code>.deb</code></li>
    <li><strong>Wayland</strong> — เพิ่มผู้ใช้เข้ากลุ่ม <code>input</code> ด้วย <code>usermod -aG input $USER</code></li>
  </ul>

  <h2>สถานะปัจจุบัน</h2>
  <p>778 ★ · 84 forks · 18 issues · 4 PR · มีเว็บ <code>kurocat.cc</code> และ skin workshop</p>

  <h2>สรุป</h2>
  <p class="done">
    KuroCat พิสูจน์ว่าแอปเล็ก ๆ ที่ทุกคนชอบ ยังมีที่ว่างให้เขียนให้ดีกว่างานสำเร็จรูปได้
    ถ้ากล้าระบุขอบเขตให้ชัด แล้วเดินให้สุดทาง — native สามแพลตฟอร์ม พร้อม MCP ให้ AI ช่วยทำสกิน
  </p>

  <footer>
    สรุปนี้เรียบเรียงจากหน้า GitHub ของ KuroCat (ข้อมูล ณ วันที่บันทึก) เพื่อใช้เป็น
    เอกสารอ้างอิงประกอบ <code>01-init.md</code> · อ้างอิงโปรเจกต์ต้นทาง: MIT License
  </footer>

</main>
</body>
</html>
