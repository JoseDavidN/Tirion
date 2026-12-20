#include "searchbar.h"

#include "icons.h"

#include <QGuiApplication>
#include <QHBoxLayout>
#include <QLabel>
#include <QLineEdit>
#include <QShortcut>
#include <QToolButton>

SearchBar::SearchBar(QWidget *parent)
    : QFrame(parent)
    , m_text(new QLineEdit)
    , m_result(new QLabel)
{
    setObjectName(QStringLiteral("searchBar"));
    m_text->setPlaceholderText(QStringLiteral("Buscar en el documento"));
    m_result->setForegroundRole(QPalette::PlaceholderText);

    auto *layout = new QHBoxLayout(this);
    layout->setContentsMargins(0, 0, 0, 0);
    layout->addWidget(m_text, 1);
    layout->addWidget(m_result);
    const auto addButton = [this, layout](icons::Shape shape, const QString &toolTip, auto action) {
        auto *button = new QToolButton;
        button->setIcon(icons::get(shape));
        button->setAutoRaise(true);
        button->setFocusPolicy(Qt::NoFocus);
        button->setToolTip(toolTip);
        connect(button, &QToolButton::clicked, this, action);
        layout->addWidget(button);
    };
    addButton(icons::Shape::Up, QStringLiteral("Anterior (Mayús+Intro)"), [this] { emit stepRequested(-1); });
    addButton(icons::Shape::Down, QStringLiteral("Siguiente (Intro)"), [this] { emit stepRequested(1); });
    addButton(icons::Shape::Close, QStringLiteral("Cerrar (Esc)"), [this] { close(); });

    connect(m_text, &QLineEdit::textChanged, this, &SearchBar::textChanged);
    connect(m_text, &QLineEdit::returnPressed, this, [this] {
        const bool backwards = QGuiApplication::keyboardModifiers().testFlag(Qt::ShiftModifier);
        emit stepRequested(backwards ? -1 : 1);
    });
    auto *escape = new QShortcut(Qt::Key_Escape, this);
    escape->setContext(Qt::WidgetWithChildrenShortcut);
    connect(escape, &QShortcut::activated, this, [this] { close(); });
}

QString SearchBar::text() const
{
    return isHidden() ? QString() : m_text->text();
}

void SearchBar::open()
{
    show();
    m_text->setFocus();
    m_text->selectAll();
}

void SearchBar::setResult(const QString &result)
{
    m_result->setText(result);
}

void SearchBar::close()
{
    hide();
    emit closed();
}
