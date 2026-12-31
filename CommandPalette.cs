using System.Globalization;
using System.Text;

namespace FolderDlnaServer;

/// <summary>Un comando del menú: metadatos para buscar y mostrar; la acción vive en MainForm.</summary>
internal sealed record CommandItem(string Id, string Group, string Title, string Keywords)
{
    public override string ToString() => Title;
}

/// <summary>
/// Catálogo fijo de secciones y acciones. Las etiquetas que dependen del estado se resuelven al abrir
/// el menú; los ids son estables y MainForm los traduce a acciones.
/// </summary>
internal static class CommandCatalog
{
    public static IReadOnlyList<CommandItem> Build(bool running, bool darkTheme) => new[]
    {
        new CommandItem("nav.inicio", "Ir", "Inicio", "inicio hogar principal resumen estado servidor home"),
        new CommandItem("nav.carpetas", "Ir", "Carpetas", "carpetas biblioteca archivos compartir videos musica imagenes"),
        new CommandItem("nav.reproductores", "Ir", "Reproductores", "reproductores television tv equipos clientes players dispositivos"),
        new CommandItem("nav.actividad", "Ir", "Actividad", "actividad registro historial log eventos movimientos"),
        new CommandItem("nav.opciones", "Ir", "Opciones", "opciones ajustes configuracion preferencias settings"),

        new CommandItem(
            "server.toggle",
            "Servidor",
            running ? "Detener servidor" : "Iniciar servidor",
            running
                ? "servidor detener apagar parar stop"
                : "servidor encender iniciar prender compartir start"),
        new CommandItem("server.copy", "Servidor", "Copiar dirección", "copiar direccion url enlace servidor"),
        new CommandItem("server.rescan", "Servidor", "Reescanear biblioteca", "reescanear escanear actualizar biblioteca archivos"),
        new CommandItem("folders.add", "Servidor", "Agregar carpeta", "agregar anadir carpeta compartir biblioteca"),

        new CommandItem(
            "app.theme",
            "Sistema",
            darkTheme ? "Cambiar a tema claro" : "Cambiar a tema oscuro",
            darkTheme
                ? "tema claro apariencia color cambiar aclarar"
                : "tema oscuro apariencia color cambiar oscurecer"),
        new CommandItem("app.updates", "Sistema", "Buscar actualizaciones", "buscar actualizaciones actualizar version github update")
    };
}

/// <summary>Búsqueda tolerante a mayúsculas y acentos, ordenada por cercanía al título.</summary>
internal static class CommandSearch
{
    public static IReadOnlyList<CommandItem> Filter(IReadOnlyList<CommandItem> commands, string? query)
    {
        var normalizedQuery = Normalize(query);
        if (normalizedQuery.Length == 0)
        {
            return commands;
        }

        var tokens = normalizedQuery.Split(' ', StringSplitOptions.RemoveEmptyEntries);
        var matches = new List<(CommandItem Item, int Index, int Score)>();
        for (var index = 0; index < commands.Count; index++)
        {
            var item = commands[index];
            var title = Normalize(item.Title);
            var keywords = Normalize(item.Keywords);
            var group = Normalize(item.Group);
            var titleWords = title.Split(' ', StringSplitOptions.RemoveEmptyEntries);
            var keywordWords = keywords.Split(' ', StringSplitOptions.RemoveEmptyEntries);
            var score = 0;
            var matchesAll = true;
            foreach (var token in tokens)
            {
                var tokenScore = ScoreToken(token, title, titleWords, keywords, keywordWords, group);
                if (tokenScore == 0)
                {
                    matchesAll = false;
                    break;
                }

                score += tokenScore;
            }

            if (matchesAll)
            {
                matches.Add((item, index, score));
            }
        }

        return matches
            .OrderByDescending(match => match.Score)
            .ThenBy(match => match.Index)
            .Select(match => match.Item)
            .ToList();
    }

    /// <summary>Minúsculas, sin acentos y con espacios normalizados.</summary>
    public static string Normalize(string? text)
    {
        if (string.IsNullOrWhiteSpace(text))
        {
            return string.Empty;
        }

        var decomposed = text.Normalize(NormalizationForm.FormD);
        var builder = new StringBuilder(decomposed.Length);
        var pendingSpace = false;
        foreach (var character in decomposed)
        {
            if (CharUnicodeInfo.GetUnicodeCategory(character) == UnicodeCategory.NonSpacingMark)
            {
                continue;
            }

            if (char.IsWhiteSpace(character))
            {
                pendingSpace = builder.Length > 0;
                continue;
            }

            if (pendingSpace)
            {
                builder.Append(' ');
                pendingSpace = false;
            }

            builder.Append(char.ToLowerInvariant(character));
        }

        return builder.ToString();
    }

    private static int ScoreToken(
        string token,
        string title,
        string[] titleWords,
        string keywords,
        string[] keywordWords,
        string group)
    {
        if (title.Equals(token, StringComparison.Ordinal))
        {
            return 120;
        }

        if (title.StartsWith(token, StringComparison.Ordinal))
        {
            return 80;
        }

        if (titleWords.Any(word => word.StartsWith(token, StringComparison.Ordinal)))
        {
            return 55;
        }

        // Las coincidencias a mitad de palabra solo se aceptan desde cuatro letras para que
        // «car» no arrastre «Buscar actualizaciones».
        if (token.Length >= 4 && title.Contains(token, StringComparison.Ordinal))
        {
            return 35;
        }

        if (keywordWords.Any(word => word.StartsWith(token, StringComparison.Ordinal)))
        {
            return 25;
        }

        if (token.Length >= 4 && keywords.Contains(token, StringComparison.Ordinal))
        {
            return 12;
        }

        return group.Contains(token, StringComparison.Ordinal) ? 8 : 0;
    }
}

/// <summary>Botón compacto de la barra de título que abre el menú de comandos.</summary>
internal sealed class CommandTrigger : PaintedControl
{
    private bool _hover;
    private bool _pressed;

    public CommandTrigger()
    {
        Width = Ui.S(214);
        Height = Ui.S(30);
        Cursor = Cursors.Hand;
        TabStop = true;
        AccessibleRole = AccessibleRole.PushButton;
        AccessibleName = "Buscar o ejecutar";
        AccessibleDescription = "Abre el menú de secciones y acciones. Atajo: Ctrl+K.";
    }

    protected override void OnMouseEnter(EventArgs e)
    {
        base.OnMouseEnter(e);
        _hover = true;
        Invalidate();
    }

    protected override void OnMouseLeave(EventArgs e)
    {
        base.OnMouseLeave(e);
        _hover = false;
        _pressed = false;
        Invalidate();
    }

    protected override void OnMouseDown(MouseEventArgs e)
    {
        base.OnMouseDown(e);
        if (e.Button == MouseButtons.Left && Enabled)
        {
            _pressed = true;
            Invalidate();
        }
    }

    protected override void OnMouseUp(MouseEventArgs e)
    {
        base.OnMouseUp(e);
        if (_pressed)
        {
            _pressed = false;
            Invalidate();
        }
    }

    protected override void OnMouseCaptureChanged(EventArgs e)
    {
        base.OnMouseCaptureChanged(e);
        if (!Capture && _pressed)
        {
            _pressed = false;
            Invalidate();
        }
    }

    protected override void OnKeyDown(KeyEventArgs e)
    {
        if (Enabled && (e.KeyCode is Keys.Enter or Keys.Space))
        {
            OnClick(EventArgs.Empty);
            e.Handled = true;
            e.SuppressKeyPress = true;
        }

        if (!e.Handled)
        {
            base.OnKeyDown(e);
        }
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        var graphics = e.Graphics;
        Ui.Quality(graphics);
        var rectangle = new RectangleF(0.5f, 0.5f, Width - 1f, Height - 1f);
        var radius = Ui.S(8);
        var fill = _pressed ? Ui.Elevated : _hover ? Ui.Hover : Ui.Surface;
        Ui.FillRounded(graphics, fill, rectangle, radius);
        Ui.StrokeRounded(graphics, _hover ? Ui.Ink3 : Ui.Line, rectangle, radius);

        var glyph = Ui.S(15);
        Ui.Icon(
            graphics,
            UiIcon.Search,
            new Rectangle(Ui.S(11), (Height - glyph) / 2, glyph, glyph),
            _hover ? Ui.Ink : Ui.Ink2);
        Ui.Text(
            graphics,
            "Buscar o ejecutar",
            Ui.Sans(13),
            _hover ? Ui.Ink : Ui.Ink2,
            new Rectangle(Ui.S(33), 0, Width - Ui.S(92), Height),
            Ui.LeftMiddle);

        var shortcut = "Ctrl K";
        Ui.Text(
            graphics,
            shortcut,
            Ui.Sans(11.5f),
            Ui.Ink2,
            new Rectangle(Width - Ui.S(52), 0, Ui.S(42), Height),
            TextFormatFlags.Right | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine | TextFormatFlags.NoPadding);

        if (Focused)
        {
            Ui.FocusRing(graphics, rectangle, radius, Ui.Accent);
        }
    }

    protected override AccessibleObject CreateAccessibilityInstance() => new CommandTriggerAccessibleObject(this);

    private sealed class CommandTriggerAccessibleObject : ControlAccessibleObject
    {
        private readonly CommandTrigger _owner;

        public CommandTriggerAccessibleObject(CommandTrigger owner)
            : base(owner)
        {
            _owner = owner;
        }

        public override string? DefaultAction => "Abrir";

        public override void DoDefaultAction() => _owner.OnClick(EventArgs.Empty);
    }
}

/// <summary>
/// Menú de comandos al estilo de una paleta de escritorio: se abre con Ctrl+K o con el botón de la
/// barra de título, filtra mientras se escribe y se maneja por completo con el teclado. Sustituye
/// el contenido de la ventana (dejando visible la barra de título) para no apilar otra ventana modal.
/// </summary>
internal sealed class CommandPalette : PaintedControl
{
    private const int PanelMaxWidth = 640;
    private const int SearchHeight = 54;
    private const int FooterHeight = 34;
    private const int EmptyHeight = 126;
    private const int RowHeight = 40;
    private const int PanelPadding = 10;

    private readonly UiTextBox _search = new();
    private IReadOnlyList<CommandItem> _all = Array.Empty<CommandItem>();
    private IReadOnlyList<CommandItem> _filtered = Array.Empty<CommandItem>();
    private Rectangle _panel;
    private Rectangle _searchArea;
    private Rectangle _listArea;
    private Rectangle _footerArea;
    private int _selectedIndex = -1;
    private int _scrollOffset;
    private int _rowHeight = 40;
    private bool _suppressSearch;
    private bool _closing;

    public CommandPalette()
    {
        SetStyle(ControlStyles.Selectable, false);
        TabStop = false;
        Visible = false;
        BackColor = Ui.Window;
        AccessibleRole = AccessibleRole.Dialog;
        AccessibleName = "Menú de comandos";

        _search.Seamless = true;
        _search.PlaceholderText = "Buscar una sección o acción…";
        _search.SetAccessibility(
            "Buscar comandos",
            "Escribe para filtrar; flechas para elegir; Enter para ejecutar.");
        _search.TextChanged += (_, _) =>
        {
            if (!_suppressSearch)
            {
                ApplyFilter(_search.Text);
            }
        };
        _search.KeyDown += SearchKeyDown;
        _search.Enter += (_, _) => Invalidate();
        _search.Leave += (_, _) => Invalidate();

        Controls.Add(_search);
    }

    /// <summary>Se dispara al cerrar: con el comando elegido o con null si se descartó.</summary>
    internal event Action<CommandItem?>? Closed;

    internal bool IsOpen => Visible;

    internal void Open(IReadOnlyList<CommandItem> commands)
    {
        _all = commands.ToList();
        _selectedIndex = -1;
        _scrollOffset = 0;
        _closing = false;
        _suppressSearch = true;
        _search.Text = string.Empty;
        _suppressSearch = false;
        ApplyColors();
        Visible = true;
        BringToFront();
        ApplyFilter(string.Empty);
        _search.Focus();
        Invalidate();
    }

    internal void Dismiss() => CloseWith(null);

    internal void FocusSearch() => _search.Focus();

    internal void SetQuery(string query)
    {
        _suppressSearch = true;
        _search.Text = query;
        _suppressSearch = false;
        _search.SelectionStart = _search.TextLength;
        ApplyFilter(_search.Text);
    }

    internal void SelectIndex(int index)
    {
        if (_filtered.Count == 0)
        {
            return;
        }

        _selectedIndex = Math.Clamp(index, 0, _filtered.Count - 1);
        EnsureSelectedVisible();
        UpdateAccessibilityDescription();
        Invalidate(_listArea);
    }

    internal bool ChooseSelected()
    {
        if (_selectedIndex < 0 || _selectedIndex >= _filtered.Count)
        {
            return false;
        }

        var chosen = _filtered[_selectedIndex];
        CloseWith(chosen);
        return true;
    }

    protected override void OnPaintBackground(PaintEventArgs e) => e.Graphics.Clear(Ui.Window);

    protected override void OnPaint(PaintEventArgs e)
    {
        var graphics = e.Graphics;
        Ui.Quality(graphics);
        if (_panel.Width <= 0 || _panel.Height <= 0)
        {
            return;
        }

        var panelRect = new RectangleF(_panel.X + 0.5f, _panel.Y + 0.5f, _panel.Width - 1f, _panel.Height - 1f);
        Ui.FillRounded(graphics, Ui.Surface, panelRect, Ui.S(14));
        Ui.StrokeRounded(graphics, Ui.Line, panelRect, Ui.S(14));

        var glyph = Ui.S(17);
        Ui.Icon(
            graphics,
            UiIcon.Search,
            new Rectangle(_searchArea.X + Ui.S(15), _searchArea.Y + (_searchArea.Height - glyph) / 2, glyph, glyph),
            _search.Focused ? Ui.Ink : Ui.Ink2);

        var dividerY = _searchArea.Bottom + Ui.S(2);
        using (var divider = new Pen(_search.Focused ? Ui.Accent : Ui.Line, _search.Focused ? 2f : 1f))
        {
            graphics.DrawLine(divider, _searchArea.Left + Ui.S(10), dividerY, _searchArea.Right - Ui.S(10), dividerY);
        }

        if (_filtered.Count == 0)
        {
            var query = _search.Text.Trim();
            var title = query.Length == 0 ? "No hay comandos disponibles." : $"Sin resultados para «{query}»";
            var textLeft = _listArea.X + Ui.S(24);
            var textWidth = Math.Max(20, _listArea.Width - Ui.S(48));
            Ui.Text(
                graphics,
                title,
                Ui.Sans(14, FontStyle.Bold),
                Ui.Ink,
                new Rectangle(textLeft, _listArea.Y + Ui.S(36), textWidth, Ui.S(24)),
                Ui.LeftMiddle | TextFormatFlags.EndEllipsis);
            Ui.Text(
                graphics,
                "Prueba con «carpetas», «servidor» o «tema».",
                Ui.Sans(12.5f),
                Ui.Ink2,
                new Rectangle(textLeft, _listArea.Y + Ui.S(64), textWidth, Ui.S(20)),
                Ui.LeftMiddle | TextFormatFlags.EndEllipsis);
        }
        else
        {
            DrawRows(graphics);
        }

        var count = _filtered.Count == _all.Count
            ? Plural(_all.Count, "comando", "comandos")
            : $"{_filtered.Count} de {Plural(_all.Count, "comando", "comandos")}";
        Ui.Text(
            graphics,
            "↑↓ navegar    Enter ejecutar    Esc cerrar",
            Ui.Sans(11.5f),
            Ui.Ink2,
            new Rectangle(_footerArea.X, _footerArea.Y, Math.Max(0, _footerArea.Width - Ui.S(112)), _footerArea.Height),
            Ui.LeftMiddle);
        Ui.Text(
            graphics,
            count,
            Ui.Sans(11.5f),
            Ui.Ink2,
            new Rectangle(_footerArea.Right - Ui.S(112), _footerArea.Y, Ui.S(112), _footerArea.Height),
            TextFormatFlags.Right | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine | TextFormatFlags.NoPadding);
    }

    protected override void OnMouseMove(MouseEventArgs e)
    {
        base.OnMouseMove(e);
        if (_filtered.Count == 0 || !_listArea.Contains(e.Location))
        {
            return;
        }

        var index = IndexAt(e.Y);
        if (index >= 0 && index != _selectedIndex)
        {
            _selectedIndex = index;
            UpdateAccessibilityDescription();
            Invalidate(_listArea);
        }
    }

    protected override void OnMouseClick(MouseEventArgs e)
    {
        base.OnMouseClick(e);
        if (e.Button != MouseButtons.Left)
        {
            return;
        }

        if (!_panel.Contains(e.Location))
        {
            Dismiss();
            return;
        }

        if (_filtered.Count > 0 && _listArea.Contains(e.Location))
        {
            var index = IndexAt(e.Y);
            if (index >= 0)
            {
                _selectedIndex = index;
                UpdateAccessibilityDescription();
                Invalidate(_listArea);
                ChooseSelected();
            }
        }
    }

    protected override void OnMouseWheel(MouseEventArgs e)
    {
        base.OnMouseWheel(e);
        if (_filtered.Count > 0 && _listArea.Contains(e.Location))
        {
            ScrollRows(-Math.Sign(e.Delta) * 2);
        }
    }

    protected override void OnLayout(LayoutEventArgs levent)
    {
        base.OnLayout(levent);
        LayoutContent();
    }

    protected override void OnResize(EventArgs e)
    {
        base.OnResize(e);
        LayoutContent();
        Invalidate();
    }

    private void ApplyColors()
    {
        _search.Font = Ui.Sans(16);
        _search.ApplyTheme();
    }

    private void ApplyFilter(string query)
    {
        _filtered = CommandSearch.Filter(_all, query);
        _selectedIndex = _filtered.Count > 0 ? 0 : -1;
        _scrollOffset = 0;
        UpdateAccessibilityDescription();
        LayoutContent();
        Invalidate();
    }

    private void LayoutContent()
    {
        if (Width <= 0 || Height <= 0)
        {
            return;
        }

        var margin = Ui.S(24);
        var panelWidth = Math.Min(Ui.S(PanelMaxWidth), Math.Max(Ui.S(360), Width - margin * 2));
        var padding = Ui.S(PanelPadding);
        var searchHeight = Ui.S(SearchHeight);
        var footerHeight = Ui.S(FooterHeight);
        var rowHeight = Ui.S(RowHeight);
        var gap = Ui.S(4);

        _rowHeight = rowHeight;
        var maxList = Math.Max(
            Ui.S(80),
            Height - margin * 2 - padding * 2 - searchHeight - footerHeight - gap - Ui.S(6));
        // La parte superior se calcula con el catálogo completo: al filtrar, el buscador no se mueve
        // y la tarjeta solo se acorta por abajo.
        var fullListHeight = Math.Min(_all.Count == 0 ? Ui.S(EmptyHeight) : _all.Count * rowHeight, maxList);
        var fullPanelHeight = padding + searchHeight + gap + fullListHeight + footerHeight + Ui.S(4);
        var top = Math.Max(Ui.S(16), (Height - fullPanelHeight) / 2 - Ui.S(16));
        if (top + fullPanelHeight > Height - Ui.S(16))
        {
            top = Math.Max(Ui.S(10), Height - Ui.S(16) - fullPanelHeight);
        }

        var desiredList = _filtered.Count == 0 ? Ui.S(EmptyHeight) : _filtered.Count * rowHeight;
        var listHeight = Math.Min(desiredList, maxList);
        var panelHeight = padding + searchHeight + gap + listHeight + footerHeight + Ui.S(4);
        var left = Math.Max(Ui.S(12), (Width - panelWidth) / 2);
        _panel = new Rectangle(left, top, panelWidth, panelHeight);
        _searchArea = new Rectangle(left + padding, top + padding, panelWidth - padding * 2, searchHeight);
        _listArea = new Rectangle(left + Ui.S(6), _searchArea.Bottom + gap, panelWidth - Ui.S(12), listHeight);
        _footerArea = new Rectangle(
            left + padding + Ui.S(4),
            _listArea.Bottom,
            panelWidth - padding * 2 - Ui.S(8),
            footerHeight);
        _scrollOffset = Math.Clamp(_scrollOffset, 0, MaxScroll);

        var textX = _searchArea.X + Ui.S(44);
        var textWidth = Math.Max(Ui.S(40), _searchArea.Right - Ui.S(16) - textX);
        var textHeight = Ui.S(30);
        var textY = _searchArea.Y + (_searchArea.Height - textHeight) / 2;
        _search.SetBounds(textX, textY, textWidth, textHeight);
    }

    private int MaxScroll => Math.Max(0, _filtered.Count * _rowHeight - _listArea.Height);

    private void DrawRows(Graphics graphics)
    {
        var previousClip = graphics.Clip;
        try
        {
            graphics.SetClip(_listArea);
            var top = _listArea.Top - _scrollOffset;
            for (var index = 0; index < _filtered.Count; index++)
            {
                var row = new Rectangle(_listArea.X, top + index * _rowHeight, _listArea.Width, _rowHeight);
                if (row.Bottom <= _listArea.Top || row.Top >= _listArea.Bottom)
                {
                    continue;
                }

                DrawRow(graphics, row, _filtered[index], index == _selectedIndex);
            }
        }
        finally
        {
            graphics.Clip = previousClip;
        }

        if (MaxScroll > 0)
        {
            var trackHeight = Math.Max(Ui.S(20), _listArea.Height - Ui.S(8));
            var track = new RectangleF(_panel.Right - Ui.S(10), _listArea.Top + Ui.S(4), Ui.S(3), trackHeight);
            Ui.FillRounded(graphics, Ui.Hover, track, Ui.S(2));
            var total = _filtered.Count * _rowHeight;
            var thumbHeight = Math.Max(
                Ui.S(24),
                trackHeight * Math.Min(1f, _listArea.Height / (float)Math.Max(1, total)));
            var thumbY = track.Y + (trackHeight - thumbHeight) * Math.Clamp(_scrollOffset / (float)Math.Max(1, MaxScroll), 0f, 1f);
            Ui.FillRounded(graphics, Ui.Ink3, new RectangleF(track.X, thumbY, track.Width, thumbHeight), Ui.S(2));
        }
    }

    private static void DrawRow(Graphics graphics, Rectangle row, CommandItem item, bool selected)
    {
        var rectangle = new RectangleF(row.X + Ui.S(2), row.Y + Ui.S(2), row.Width - Ui.S(4), row.Height - Ui.S(4));
        if (selected)
        {
            Ui.FillRounded(graphics, Ui.AccentSoft, rectangle, Ui.S(7));
            Ui.FillRounded(
                graphics,
                Ui.Accent,
                new RectangleF(rectangle.X + Ui.S(1), rectangle.Y + Ui.S(9), Ui.S(3), rectangle.Height - Ui.S(18)),
                Ui.S(2));
        }

        Ui.Text(
            graphics,
            item.Title,
            Ui.Sans(13.5f, selected ? FontStyle.Bold : FontStyle.Regular),
            Ui.Ink,
            new Rectangle(row.X + Ui.S(16), row.Y, Math.Max(20, row.Width - Ui.S(128)), row.Height),
            Ui.LeftMiddle);
        Ui.Text(
            graphics,
            item.Group.ToUpperInvariant(),
            Ui.Sans(11.5f, FontStyle.Bold),
            Ui.Ink2,
            new Rectangle(row.Right - Ui.S(116), row.Y, Ui.S(100), row.Height),
            TextFormatFlags.Right | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine | TextFormatFlags.NoPadding);
    }

    private void SearchKeyDown(object? sender, KeyEventArgs e)
    {
        if (e.Control && e.KeyCode == Keys.K)
        {
            e.Handled = true;
            e.SuppressKeyPress = true;
            Dismiss();
            return;
        }

        switch (e.KeyCode)
        {
            case Keys.Escape:
                e.Handled = true;
                e.SuppressKeyPress = true;
                Dismiss();
                break;
            case Keys.Down:
                MoveSelection(1);
                e.Handled = true;
                e.SuppressKeyPress = true;
                break;
            case Keys.Up:
                MoveSelection(-1);
                e.Handled = true;
                e.SuppressKeyPress = true;
                break;
            case Keys.PageDown:
                MoveSelection(5);
                e.Handled = true;
                e.SuppressKeyPress = true;
                break;
            case Keys.PageUp:
                MoveSelection(-5);
                e.Handled = true;
                e.SuppressKeyPress = true;
                break;
            case Keys.Enter:
                e.Handled = true;
                e.SuppressKeyPress = true;
                ChooseSelected();
                break;
            case Keys.Tab:
                // El foco no sale del buscador: así el menú sigue siendo modal con teclado.
                e.Handled = true;
                e.SuppressKeyPress = true;
                break;
        }
    }

    private void MoveSelection(int delta)
    {
        if (_filtered.Count == 0)
        {
            return;
        }

        var current = _selectedIndex < 0 ? 0 : _selectedIndex;
        var next = Math.Clamp(current + delta, 0, _filtered.Count - 1);
        if (next == _selectedIndex)
        {
            return;
        }

        _selectedIndex = next;
        EnsureSelectedVisible();
        UpdateAccessibilityDescription();
        Invalidate(_listArea);
    }

    private void EnsureSelectedVisible()
    {
        if (_filtered.Count == 0 || _selectedIndex < 0 || _listArea.Height <= 0)
        {
            return;
        }

        var top = _selectedIndex * _rowHeight;
        var bottom = top + _rowHeight;
        if (top < _scrollOffset)
        {
            _scrollOffset = top;
        }
        else if (bottom > _scrollOffset + _listArea.Height)
        {
            _scrollOffset = bottom - _listArea.Height;
        }

        _scrollOffset = Math.Clamp(_scrollOffset, 0, MaxScroll);
    }

    private void ScrollRows(int deltaRows)
    {
        if (MaxScroll <= 0)
        {
            return;
        }

        _scrollOffset = Math.Clamp(_scrollOffset + deltaRows * _rowHeight, 0, MaxScroll);
        Invalidate(_listArea);
    }

    private int IndexAt(int y)
    {
        if (y < _listArea.Top || y >= _listArea.Bottom)
        {
            return -1;
        }

        var index = (y - _listArea.Top + _scrollOffset) / Math.Max(1, _rowHeight);
        return index >= 0 && index < _filtered.Count ? index : -1;
    }

    private void UpdateAccessibilityDescription()
    {
        var selected = _selectedIndex >= 0 && _selectedIndex < _filtered.Count
            ? _filtered[_selectedIndex].Title
            : "Sin resultados";
        _search.SetAccessibility(
            "Buscar comandos",
            $"{_filtered.Count} de {_all.Count} comandos. Seleccionado: {selected}. Usa flechas para elegir y Enter para ejecutar.");
    }

    private void CloseWith(CommandItem? chosen)
    {
        if (!Visible || _closing)
        {
            return;
        }

        _closing = true;
        Visible = false;
        _suppressSearch = true;
        _search.Text = string.Empty;
        _suppressSearch = false;
        _filtered = Array.Empty<CommandItem>();
        _all = Array.Empty<CommandItem>();
        _selectedIndex = -1;
        _scrollOffset = 0;
        _closing = false;
        Closed?.Invoke(chosen);
    }

    private static string Plural(int count, string singular, string plural) =>
        $"{ViewFormat.Thousands(count)} {(count == 1 ? singular : plural)}";
}
