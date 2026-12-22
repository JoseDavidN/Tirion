// Pruebas de la unión entre Rust y Qt.
#include "core.h"
#include "documentview.h"
#include "mainwindow.h"
#include "searchbar.h"
#include "sidebar.h"
#include "theme.h"

#include <QDesktopServices>
#include <QDir>
#include <QFile>
#include <QImage>
#include <QLabel>
#include <QLineEdit>
#include <QAbstractTextDocumentLayout>
#include <QScrollBar>
#include <QTabBar>
#include <QTemporaryDir>
#include <QTextBlock>
#include <QTextFrame>
#include <QToolButton>
#include <QtTest>

#include <algorithm>
#include <cmath>
#include <cstdio>

class TestApp : public QObject
{
    Q_OBJECT

public slots:
    void recordUrl(const QUrl &url) { m_openedUrls.append(url); }

private:
    QList<QUrl> m_openedUrls;

    static QString writeFile(const QTemporaryDir &dir, const QString &name, const QByteArray &text)
    {
        QFile file(dir.filePath(name));
        if (!file.open(QIODevice::WriteOnly) || file.write(text) != text.size())
            qFatal("No se pudo escribir el archivo de prueba");
        return file.fileName();
    }

    static void show(DocumentView &view, const QByteArray &markdown)
    {
        QTemporaryDir dir;
        const QString path = writeFile(dir, QStringLiteral("a.md"), markdown);
        view.showDocument(path, core::loadHtml(path).value());
    }

private slots:
    void showsDocument()
    {
        QTemporaryDir dir;
        const QString path = writeFile(dir, QStringLiteral("ñandú.md"),
                                       "# Título <x>literal</x>\n\nñ & 日本");
        MainWindow window;
        QVERIFY(window.openDocument(path, MainWindow::OpenIn::CurrentTab).has_value());
        QCOMPARE(window.windowTitle(), QStringLiteral("ñandú.md"));
        const auto *view = window.findChild<DocumentView *>();
        QVERIFY(view);
        QVERIFY(view->isReadOnly());
        QCOMPARE(view->toPlainText(), QStringLiteral("Título <x>literal</x>\nñ & 日本"));
    }

    void rendersTasksAndTables()
    {
        DocumentView view;
        show(view, "- [x] a\n- [ ] b\n\n| c |\n|---|\n| d |\n");
        const QTextBlock first = view.document()->begin();
        QCOMPARE(first.blockFormat().marker(), QTextBlockFormat::MarkerType::Checked);
        QCOMPARE(first.next().blockFormat().marker(), QTextBlockFormat::MarkerType::Unchecked);
        QCOMPARE(view.document()->rootFrame()->childFrames().size(), 1);
    }

    void rendersAllowedHtml()
    {
        DocumentView view;
        show(view, "<h1 align=\"center\">\nUno<br>\n</h1>\n\n<div align=\"center\">\n\ndos\n\n</div>\n\ntres");
        const QTextDocument &document = *view.document();
        QCOMPARE(document.find(QStringLiteral("Uno")).blockFormat().alignment(), Qt::AlignHCenter);
        QCOMPARE(document.find(QStringLiteral("Uno")).blockFormat().headingLevel(), 1);
        QCOMPARE(document.find(QStringLiteral("dos")).blockFormat().alignment(), Qt::AlignHCenter);
        QVERIFY(document.find(QStringLiteral("tres")).blockFormat().alignment() != Qt::AlignHCenter);
    }

    void loadsOnlyLocalImages()
    {
        QTemporaryDir dir;
        QImage big(4000, 10, QImage::Format_RGB32);
        big.fill(Qt::red);
        QVERIFY(big.save(dir.filePath(QStringLiteral("una foto.png"))));

        DocumentView view;
        view.showDocument(dir.filePath(QStringLiteral("a.md")), QString());
        const auto image = [&view](const QString &url) {
            return view.document()->resource(QTextDocument::ImageResource, QUrl(url)).value<QImage>();
        };
        QCOMPARE(image(QStringLiteral("una%20foto.png")).width(), 1600);
        QVERIFY(!image(QStringLiteral("falta.png")).isNull()); // aviso dibujado
        QVERIFY(image(QStringLiteral("https://example.com/a.png")).isNull());
    }

    void followsPaletteChanges()
    {
        DocumentView view;
        show(view, "[enlace](a.md)");
        QPalette palette = view.palette();
        palette.setColor(QPalette::Link, Qt::red);
        view.setPalette(palette);
        const QTextFragment link = view.document()->begin().begin().fragment();
        QCOMPARE(link.charFormat().foreground().color(), QColor(Qt::red));
    }

    void reusesTabs()
    {
        QTemporaryDir dir;
        const QString a = writeFile(dir, QStringLiteral("a.md"), "a");
        const QString b = writeFile(dir, QStringLiteral("b & c.md"), "b");
        using OpenIn = MainWindow::OpenIn;

        MainWindow window;
        const auto *tabs = window.findChild<QTabBar *>();
        QVERIFY(window.openDocument(a, OpenIn::CurrentTab).has_value());
        QVERIFY(window.openDocument(b, OpenIn::CurrentTab).has_value());
        QCOMPARE(tabs->count(), 1);
        QCOMPARE(tabs->tabText(0), QStringLiteral("b && c.md"));

        QVERIFY(window.openDocument(a, OpenIn::NewTab).has_value());
        QCOMPARE(tabs->count(), 2);
        QVERIFY(window.openDocument(b, OpenIn::NewTab).has_value()); // ya abierto
        QCOMPARE(tabs->count(), 2);
        QCOMPARE(tabs->currentIndex(), 0);

        const auto closeFirst = [tabs] {
            qobject_cast<QToolButton *>(tabs->tabButton(0, QTabBar::RightSide))->click();
        };

        // Un error no toca las pestañas
        QVERIFY(!window.openDocument(dir.filePath(QStringLiteral("no.md")), OpenIn::CurrentTab));
        QCOMPARE(window.windowTitle(), QStringLiteral("b & c.md"));

        closeFirst();
        QCOMPARE(tabs->count(), 1);
        QCOMPARE(window.windowTitle(), QStringLiteral("a.md"));
        closeFirst();
        QCOMPARE(tabs->count(), 0);
    }

    void centersText()
    {
        DocumentView view;
        show(view, "```\n" + QByteArray(300, 'x') + "\n```");
        // El texto se reparte en el ancho visible: nada queda cortado
        const auto fits = [&view] {
            return view.document()->size().width() <= view.viewport()->width() + 1;
        };
        const auto margins = [&view] {
            const QRect area = view.viewport()->geometry();
            return std::pair(area.left(), view.width() - area.right() - 1);
        };
        view.resize(400, 300);
        view.show();
        QCOMPARE(margins().first, 0); // ventana estrecha: solo el margen del documento
        view.resize(3000, 300);
        const auto [left, right] = margins();
        QVERIFY(left > 500);
        QVERIFY(std::abs(left - right) <= view.verticalScrollBar()->width() + 1);
        QVERIFY(fits());

        // La rueda también desplaza desde el margen
        show(view, QByteArray("línea\n\n").repeated(200));
        const QPointF margin(left / 2, 150);
        QWheelEvent wheel(margin, view.mapToGlobal(margin), {}, {0, -120}, Qt::NoButton, {},
                          Qt::NoScrollPhase, false);
        QApplication::sendEvent(&view, &wheel);
        QVERIFY(view.verticalScrollBar()->value() > 0);

        // Con más zoom, la línea es más ancha
        view.setZoom(150);
        QVERIFY(margins().first < left - 100);
        QVERIFY(fits());
        // La letra del sistema
        QFont small = view.font();
        small.setPointSizeF(small.pointSizeF() / 2);
        view.setFont(small);
        QVERIFY(margins().first > left);
        QVERIFY(fits());
    }

    void drawsCodeBlockBackground()
    {
        MainWindow window;
        QTemporaryDir dir;
        const QString path = writeFile(dir, QStringLiteral("a.md"),
                                       "> cita\n\n```\ncódigo\n```\n\n| a |\n|---|\n");
        QVERIFY(window.openDocument(path, MainWindow::OpenIn::NewTab).has_value());
        const auto *view = window.findChild<DocumentView *>();
        window.show();
        const QList<QTextFrame *> frames = view->document()->rootFrame()->childFrames();
        QCOMPARE(frames.size(), 3);
        const QImage image = window.grab().toImage();
        const QColor background = theme::codeBackground(view->palette());
        const auto colorAt = [&](const QTextFrame *frame, int dx, int dy) {
            QTextCursor cursor = frame->firstCursorPosition();
            const QPoint text = view->cursorRect(cursor).topLeft();
            return image.pixelColor(view->viewport()->mapTo(&window, text + QPoint(dx, dy)));
        };
        // El fondo rodea el texto por arriba y por la izquierda, y no va más allá
        QCOMPARE(colorAt(frames.at(1), -8, 5), background);
        QCOMPARE(colorAt(frames.at(1), 30, -8), background);
        QCOMPARE(colorAt(frames.at(1), 400, 5), background);
        QVERIFY(colorAt(frames.at(1), -16, 5) != background);
        QVERIFY(colorAt(frames.at(1), 30, -16) != background);
        QVERIFY(colorAt(frames.at(0), 400, 5) != background); // cita
    }

    void colorsCode()
    {
        DocumentView view;
        show(view, "```bash\necho 'a' # b\n```\n\n```otro\necho c\n```");
        QCOMPARE(view.toPlainText().count(QStringLiteral("echo")), 2);
        const auto color = [&view](const QString &text) {
            return view.document()->find(text).charFormat().foreground().color();
        };
        const QSet<QRgb> colors{color(QStringLiteral("echo")).rgb(),
                                color(QStringLiteral("'a'")).rgb(),
                                color(QStringLiteral("# b")).rgb(),
                                color(QStringLiteral("echo c")).rgb()};
        QCOMPARE(colors.size(), 4);
    }

    void restylesOnPaletteChange()
    {
        const QPalette original = QGuiApplication::palette();
        MainWindow window;
        window.show();
        QPalette palette = original;
        palette.setColor(QPalette::Base, QColor(0x123456));
        QApplication::setPalette(palette);
        QCoreApplication::processEvents();
        QVERIFY(window.styleSheet().contains(QStringLiteral("#123456")));
        QApplication::setPalette(original);
    }

    void togglesTasksInFile()
    {
        QTemporaryDir dir;
        const QByteArray text = "# T\n\n" + QByteArray("párrafo\n\n").repeated(80)
                                + "- [ ] **a** uno\n- [x] b\n\n  otro\n\n- [ ] `c`\n\n| t |\n|---|\n";
        const QString path = writeFile(dir, QStringLiteral("a.md"), text);
        MainWindow window;
        QVERIFY(window.openDocument(path, MainWindow::OpenIn::NewTab).has_value());
        window.show();
        auto *view = window.findChild<DocumentView *>();
        view->document()->documentLayout()->documentSize();
        view->verticalScrollBar()->setValue(view->verticalScrollBar()->maximum());

        const auto clickBox = [view](const QString &task, int dx) {
            const QTextBlock block = view->document()->find(task).block();
            const QPoint start = view->cursorRect(QTextCursor(block)).center();
            QTest::mouseClick(view->viewport(), Qt::LeftButton, {}, start + QPoint(dx, 0));
        };
        const auto contents = [&path] {
            QFile file(path);
            return file.open(QIODevice::ReadOnly) ? file.readAll() : QByteArray();
        };

        clickBox(QStringLiteral("a uno"), 10); // el texto no es la casilla
        clickBox(QStringLiteral("otro"), -10); // ni el segundo párrafo de una tarea
        QCOMPARE(contents(), text);

        const int position = view->verticalScrollBar()->value();
        QVERIFY(position > 0);
        clickBox(QStringLiteral("a uno"), -10);
        clickBox(QStringLiteral("b"), -10);
        clickBox(QStringLiteral("c"), -10);
        QByteArray expected = text;
        expected.replace("- [x] b", "- [ ] b").replace("- [ ] **a", "- [x] **a").replace("- [ ] `c", "- [x] `c");
        QCOMPARE(contents(), expected);
        QCOMPARE(view->verticalScrollBar()->value(), position);
        QCOMPARE(view->document()->find(QStringLiteral("a uno")).blockFormat().marker(),
                 QTextBlockFormat::MarkerType::Checked);
    }

    void followsChangesOnDisk()
    {
        QTemporaryDir dir;
        const QByteArray filler = QByteArray("párrafo\n\n").repeated(200);
        const QString path = writeFile(dir, QStringLiteral("a.md"), filler + "uno");
        const QString other = writeFile(dir, QStringLiteral("b.md"), "otro");
        MainWindow window;
        QVERIFY(window.openDocument(other, MainWindow::OpenIn::NewTab).has_value());
        QVERIFY(window.openDocument(path, MainWindow::OpenIn::CurrentTab).has_value());
        window.show();
        auto *view = window.findChild<DocumentView *>();
        auto *notice = window.findChild<QLabel *>(QStringLiteral("notice"));
        view->document()->documentLayout()->documentSize();
        view->verticalScrollBar()->setValue(1000);
        const auto shows = [view](const char *text) {
            return view->toPlainText().endsWith(QString::fromUtf8(text));
        };

        writeFile(dir, QStringLiteral("a.md"), filler + "dos"); // escritura directa
        QTRY_VERIFY(shows("dos"));
        QCOMPARE(view->verticalScrollBar()->value(), 1000);

        const QString temporary = writeFile(dir, QStringLiteral("a.md~"), filler + "tres"); // reemplazo
        QCOMPARE(std::rename(qPrintable(temporary), qPrintable(path)), 0);
        QTRY_VERIFY(shows("tres"));

        QVERIFY(QFile::remove(path));
        QTRY_VERIFY(notice->isVisible());
        QVERIFY(shows("tres"));
        writeFile(dir, QStringLiteral("a.md"), filler + "cuatro");
        QTRY_VERIFY(shows("cuatro"));
        QVERIFY(!notice->isVisible());
    }

    void opensLinks()
    {
        QTemporaryDir dir;
        const QByteArray filler = QByteArray("texto\n\n").repeated(100);
        writeFile(dir, QStringLiteral("b c.md"), filler + "## ¿Qué es?\n\n" + filler);
        writeFile(dir, QStringLiteral("programa.desktop"), "x");
        const QString path = writeFile(dir, QStringLiteral("a.md"), "# Índice\n\n" + filler + "# Fin\n\n" + filler);
        MainWindow window;
        QVERIFY(window.openDocument(path, MainWindow::OpenIn::NewTab).has_value());
        window.show();
        const auto *tabs = window.findChild<QTabBar *>();
        auto *view = window.findChild<DocumentView *>();
        const auto follow = [&view](const char *link) {
            emit view->anchorClicked(QUrl(QString::fromUtf8(link)));
        };

        follow("#fin");
        QVERIFY(view->verticalScrollBar()->value() > 0);
        follow("#índice");
        QVERIFY(view->verticalScrollBar()->value() < 50);

        QDesktopServices::setUrlHandler(QStringLiteral("https"), this, "recordUrl");
        QDesktopServices::setUrlHandler(QStringLiteral("file"), this, "recordUrl");
        follow("https://example.com/a?b=c");
        QCOMPARE(m_openedUrls, QList<QUrl>{QUrl(QStringLiteral("https://example.com/a?b=c"))});
        follow("programa.desktop"); // nunca se ejecuta nada
        follow("javascript:alert(1)");
        QCOMPARE(m_openedUrls.size(), 1);
        QCOMPARE(window.windowTitle(), QStringLiteral("a.md"));
        QDesktopServices::unsetUrlHandler(QStringLiteral("https"));
        QDesktopServices::unsetUrlHandler(QStringLiteral("file"));

        follow("./b%20c.md#qué-es");
        QCOMPARE(window.windowTitle(), QStringLiteral("b c.md"));
        QCOMPARE(tabs->count(), 1);
        QVERIFY(view->verticalScrollBar()->value() > 0);
        emit view->linkClicked(QUrl::fromLocalFile(path), true);
        QCOMPARE(tabs->count(), 2);
    }

    void searchesText()
    {
        QTemporaryDir dir;
        const QString path = writeFile(dir, QStringLiteral("a.md"),
                                       "Uno\n\n" + QByteArray("x\n\n").repeated(200) + "| uno |\n|---|\n| **U**NO |\n");
        MainWindow window;
        QVERIFY(window.openDocument(path, MainWindow::OpenIn::NewTab).has_value());
        window.show();
        QVERIFY(QTest::qWaitForWindowActive(&window));
        auto *view = window.findChild<DocumentView *>();
        auto *bar = window.findChild<SearchBar *>();
        QVERIFY(!bar->isVisible());

        QTest::keyClick(&window, Qt::Key_F, Qt::ControlModifier);
        QVERIFY(bar->isVisible());
        auto *input = bar->findChild<QLineEdit *>();
        QTest::keyClicks(input, QStringLiteral("uno"));
        QCOMPARE(view->searchResult(), QStringLiteral("1 de 3"));
        QCOMPARE(view->extraSelections().size(), 3);
        QTest::keyClick(input, Qt::Key_Return);
        QCOMPARE(view->searchResult(), QStringLiteral("2 de 3"));
        QVERIFY(view->verticalScrollBar()->value() > 0);

        writeFile(dir, QStringLiteral("a.md"), "uno"); // el archivo cambia durante la búsqueda
        QTRY_COMPARE(view->searchResult(), QStringLiteral("1 de 1"));
        QCOMPARE(bar->findChild<QLabel *>()->text(), QStringLiteral("1 de 1"));

        QTest::keyClicks(input, QStringLiteral("z"));
        QCOMPARE(view->searchResult(), QStringLiteral("Sin resultados"));
        QTest::keyClick(input, Qt::Key_Return);
        QTest::keyClick(input, Qt::Key_Escape);
        QVERIFY(!bar->isVisible());
        QVERIFY(view->extraSelections().isEmpty());
    }

    void searchesFromReadingPosition()
    {
        DocumentView view;
        show(view, QByteArray("a a a a\n\n").repeated(500) + "## Fin\n\naz\n\n" + QByteArray("b\n\n").repeated(100));
        view.show();
        view.scrollToSection(QStringLiteral("fin"));
        const int position = view.verticalScrollBar()->value();
        view.search(QStringLiteral("a")); // más coincidencias antes que el máximo
        view.search(QStringLiteral("az"));
        QCOMPARE(view.searchResult(), QStringLiteral("1 de 1"));
        QCOMPARE(view.verticalScrollBar()->value(), position);
        view.search(QStringLiteral("a"));
        QCOMPARE(view.verticalScrollBar()->value(), position);
        view.stepMatch(1); // tras la última, vuelve a la primera
        QVERIFY(view.searchResult().startsWith(QStringLiteral("1 de ")));
    }

    void zoomsAndScrollsWithKeys()
    {
        QTemporaryDir dir;
        QByteArray text;
        for (int line = 0; line < 300; ++line)
            text += "línea " + QByteArray::number(line) + "\n\n";
        MainWindow window;
        QVERIFY(window.openDocument(writeFile(dir, QStringLiteral("a.md"), text), MainWindow::OpenIn::NewTab));
        window.show();
        QVERIFY(QTest::qWaitForWindowActive(&window));
        auto *view = window.findChild<DocumentView *>();
        const auto *scroll = view->verticalScrollBar();

        QTest::keyClicks(view, QStringLiteral("jj"));
        const int down = scroll->value();
        QVERIFY(down > 0);
        QTest::keyClicks(view, QStringLiteral("k"));
        QCOMPARE(scroll->value(), down / 2);
        QTest::keyClicks(view, QStringLiteral("G"));
        QVERIFY(scroll->value() > 0);
        QCOMPARE(scroll->value(), scroll->maximum());

        view->verticalScrollBar()->setValue(scroll->maximum() / 2);
        const auto topLine = [view] { return view->cursorForPosition({0, 0}).blockNumber(); };
        const int line = topLine();
        const qreal size = view->font().pointSizeF();
        QTest::keyClick(&window, Qt::Key_Plus, Qt::ControlModifier);
        QTest::keyClick(&window, Qt::Key_Plus, Qt::ControlModifier);
        QCOMPARE(view->font().pointSizeF(), size * 1.2);
        QVERIFY(std::abs(topLine() - line) <= 1);
        QTest::keyClick(&window, Qt::Key_0, Qt::ControlModifier);
        QCOMPARE(view->font().pointSizeF(), size);

        QTest::keyClicks(view, QStringLiteral("g"));
        QCOMPARE(scroll->value(), 0);
        QTest::keyClicks(view, QStringLiteral("q"));
        QVERIFY(!window.isVisible());
    }

    void navigatesFolder()
    {
        QTemporaryDir dir;
        QVERIFY(QDir(dir.path()).mkdir(QStringLiteral("sub")));
        writeFile(dir, QStringLiteral("a.md"), "a");
        writeFile(dir, QStringLiteral("b.MD"), "b");
        writeFile(dir, QStringLiteral("nota.txt"), "no");

        MainWindow window;
        window.openFolder(dir.path());
        window.show();
        auto *sidebar = window.findChild<Sidebar *>();
        QVERIFY(sidebar && sidebar->isVisible());
        const auto buttons = window.findChildren<QToolButton *>();
        QVERIFY(std::ranges::any_of(buttons, [](const QToolButton *button) {
            return button->isVisible() && button->isCheckable(); // también sin pestañas
        }));
        const auto *model = sidebar->model();
        QTRY_COMPARE(model->rowCount(sidebar->rootIndex()), 3); // sub, a.md y b.MD

        const auto click = [&](const QString &name, Qt::MouseButton button) {
            const auto found = model->match(model->index(0, 0, sidebar->rootIndex()),
                                            Qt::DisplayRole, name, 1, Qt::MatchExactly);
            QCOMPARE(found.size(), 1);
            QTest::mouseClick(sidebar->viewport(), button, {},
                              sidebar->visualRect(found.first()).center());
        };
        const auto *tabs = window.findChild<QTabBar *>();
        click(QStringLiteral("a.md"), Qt::LeftButton);
        QCOMPARE(tabs->count(), 1);
        click(QStringLiteral("b.MD"), Qt::MiddleButton);
        QCOMPARE(tabs->count(), 2);
        QCOMPARE(sidebar->currentIndex().data().toString(), QStringLiteral("b.MD"));
        click(QStringLiteral("sub"), Qt::LeftButton);
        QCOMPARE(tabs->count(), 2);

        // Con el foco en el panel
        sidebar->setFocus();
        const int tab = tabs->currentIndex();
        QTest::keyClick(sidebar, Qt::Key_Tab, Qt::ControlModifier);
        QCOMPARE(tabs->currentIndex(), 1 - tab);
        QTest::keyClick(sidebar, Qt::Key_Backtab, Qt::ControlModifier | Qt::ShiftModifier);
        QCOMPARE(tabs->currentIndex(), tab);
        QTest::keyClick(sidebar, Qt::Key_W, Qt::ControlModifier);
        QCOMPARE(tabs->count(), 1);

        QTest::keyClick(&window, Qt::Key_B, Qt::ControlModifier);
        QVERIFY(!sidebar->isVisible());
        QTest::keyClick(&window, Qt::Key_B, Qt::ControlModifier);
        QVERIFY(sidebar->isVisible());
    }

    void headingColorsAreReadable_data()
    {
        QTest::addColumn<QColor>("base");
        QTest::addColumn<QColor>("accent");
        QTest::newRow("amatista") << QColor(0x1e1530) << QColor(0xb98cff);
        QTest::newRow("oscuro") << QColor(0x101010) << QColor(0x103060);
        QTest::newRow("claro") << QColor(Qt::white) << QColor(0x308cc6);
        QTest::newRow("claro con acento claro") << QColor(Qt::white) << QColor(0xffee88);
        QTest::newRow("acento gris") << QColor(Qt::white) << QColor(0x808080);
    }

    void headingColorsAreReadable()
    {
        QFETCH(QColor, base);
        QFETCH(QColor, accent);
        QPalette palette;
        palette.setColor(QPalette::Base, base);
        palette.setColor(QPalette::Window, base);
        palette.setColor(QPalette::Highlight, accent);
        const auto luminance = [](const QColor &color) {
            const auto linear = [](double c) {
                return c <= 0.04045 ? c / 12.92 : std::pow((c + 0.055) / 1.055, 2.4);
            };
            return 0.2126 * linear(color.redF()) + 0.7152 * linear(color.greenF())
                   + 0.0722 * linear(color.blueF());
        };
        for (const QColor &color : theme::headingColors(palette)) {
            const double a = luminance(color);
            const double b = luminance(base);
            QVERIFY((std::max(a, b) + 0.05) / (std::min(a, b) + 0.05) >= 4.5);
        }
    }

    void opensManySectionsQuickly()
    {
        QByteArray text;
        for (int i = 0; i < 8000; ++i)
            text += "## Sección " + QByteArray::number(i) + "\n\n";
        DocumentView view;
        QElapsedTimer timer;
        timer.start();
        show(view, text);
        QVERIFY2(timer.elapsed() < 2000, qPrintable(QString::number(timer.elapsed())));
        view.show();
        view.scrollToSection(QStringLiteral("sección-7000"));
        QVERIFY(view.cursorForPosition({30, 10}).block().text().contains(QStringLiteral("7000")));
    }

    void survivesDeepNesting()
    {
        DocumentView view;
        show(view, QByteArray("> ").repeated(20000) + "fin");
        QVERIFY(view.toPlainText().contains(QStringLiteral("fin")));
    }

    void reportsMissingFile()
    {
        const auto html = core::loadHtml(QStringLiteral("/no/existe.md"));
        QVERIFY(!html.has_value());
        QCOMPARE(html.error(), QStringLiteral("el archivo no existe"));
    }

    void acceptsEmptyPath()
    {
        QVERIFY(!core::loadHtml(QString()).has_value());
    }
};

QTEST_MAIN(TestApp)
#include "tst_app.moc"
