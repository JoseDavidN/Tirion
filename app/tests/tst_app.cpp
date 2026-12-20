// Pruebas de la unión entre Rust y Qt.
#include "core.h"
#include "mainwindow.h"

#include <QFile>
#include <QTemporaryDir>
#include <QTextBrowser>
#include <QtTest>

class TestApp : public QObject
{
    Q_OBJECT

private slots:
    void showsFileText()
    {
        QTemporaryDir dir;
        const QString path = dir.filePath(QStringLiteral("ñandú.md"));
        QFile file(path);
        QVERIFY(file.open(QIODevice::WriteOnly));
        const QString text = QStringLiteral("# Título <b>literal</b>\n  ñ & 日本");
        file.write(text.toUtf8());
        file.close();

        const auto html = core::loadHtml(path);
        QVERIFY(html.has_value());

        MainWindow window;
        window.showDocument(path, *html);
        QCOMPARE(window.windowTitle(), QStringLiteral("ñandú.md"));
        const auto *view = window.findChild<QTextBrowser *>();
        QVERIFY(view);
        QVERIFY(view->isReadOnly());
        QCOMPARE(view->toPlainText(), text);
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
