# ClassCalc

**A free, open-source alternative to the Casio fx-991ARX scientific calculator, made for teachers.**

ClassCalc is a desktop calculator for Windows, written in Rust. Put it on the projector and explain every key and every step to your students. The key order and the menus follow the fx-991ARX, in Arabic and in English.

<p align="center"><img src="docs/classcalc.png" alt="ClassCalc" width="300"></p>

- Fractions, roots, powers, integrals and sums written as in the book
- Equations, matrices, vectors, complex numbers, base-n
- Statistics, tables, spreadsheet, SOLVE and CALC
- Works offline

Made by **Eng. Karim Seleem**. Please keep me in your prayers.

> ClassCalc is an independent project. It is not made by, linked to or endorsed by CASIO. "Casio" and "fx-991ARX" are named only to say which calculator this is an alternative to; the names belong to their owner.

---

<div dir="rtl">

## بالعربي

**بديل مجاني ومفتوح المصدر لحاسبة Casio fx-991ARX، معمول للمدرسين.**

برنامج ديسكتوب لويندوز مكتوب بلغة Rust. اعرضه على الشاشة واشرح للطلاب كل زرار وكل خطوة. ترتيب الزراير والقوايم زي fx-991ARX، بالعربي والإنجليزي، وبيشتغل من غير إنترنت.

المشروع من عمل **المهندس كريم سليم**، وأرجو الدعاء ليّا بالتوفيق.

المشروع مستقل، ومش تابع لشركة Casio ولا معتمد منها. اسم الآلة مذكور بس عشان نوضّح البرنامج بديل لإيه.

أشكال حروف الشاشة والأيقونات متاخدة نقطة بنقطة من صور الشاشات في كتيب الآلة ومن شاشة محاكي 991EX على الإنترنت. شكل الجسم والزراير متاخد من صورة للآلة، وكتابة الزراير مرسومة بخطوط في `app/src/label.rs`.

## لوحة المفاتيح

| المفتاح | الوظيفة |
|---|---|
| الأرقام و `+ - * / . ( )` | زي ما هي |
| `Enter` أو `=` | الناتج |
| `Backspace` / `Esc` | DEL / AC |
| `F1` / `F2` / `F3` / `F4` | SHIFT / ALPHA / MENU / OPTN |
| `s c t l` | sin, cos, tan, ln |
| `^ r f x p ! ,` | أس، جذر، كسر، x، π، مضروب، فاصلة |

## فروق عن الآلة الأصلية

- رمز QR مش موجود.
- دوال GCD وLCM وInt وIntg و÷R وPreAns مش في الآلة. تظهر لما تدوس OPTN مرتين.

## عمل صور للشرح

    ClassCalc.exe --keys "1 frac 3 right plus 2 eq" --shot out.png

`S:sin` معناها SHIFT ثم sin، و `A:neg` معناها ALPHA ثم (−). أسماء الزراير في `core/src/keys.rs`.

## البناء من المصدر

    cargo test -p classcalc-core
    cargo build --release

على ويندوز استخدم نسخة Rust العادية (MSVC) مع Visual Studio Build Tools. نسخة GNU محتاجة `dlltool` و `as`، وربطها بالـ linker المرفق مع Rust ممكن يطلّع برنامج بيقفل عند الفتح.

## الملفات

- `core`: الحسابات والأوضاع ومنطق الزراير، من غير أي مكتبات خارجية
- `app`: النافذة والرسم (egui)
- `app/icon`: أيقونة البرنامج
- `app/font`: حروف الشاشة وأيقوناتها، ملفات نص كل `#` فيها نقطة، وتتعدل بأي محرر

</div>

## License

MIT, see [LICENSE](LICENSE).
