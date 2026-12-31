namespace FolderDlnaServer;

/// <summary>
/// Control base de la ventana 1.1.0: se pinta entero (sin controles nativos) y, si
/// <see cref="Transparent"/> es verdadero, deja ver el fondo del contenedor, como una fila dentro de
/// una tarjeta.
/// </summary>
internal abstract class PaintedControl : Control
{
    private bool _transparent;

    protected PaintedControl()
    {
        SetStyle(
            ControlStyles.AllPaintingInWmPaint
            | ControlStyles.OptimizedDoubleBuffer
            | ControlStyles.UserPaint
            | ControlStyles.ResizeRedraw
            | ControlStyles.SupportsTransparentBackColor
            | ControlStyles.Selectable,
            true);
        BackColor = Ui.Window;
    }

    /// <summary>Verdadero si el control va sobre una tarjeta y debe dejar ver su fondo.</summary>
    public bool Transparent
    {
        get => _transparent;
        set
        {
            _transparent = value;
            BackColor = value ? Color.Transparent : Ui.Window;
            Invalidate();
        }
    }

    protected override void OnPaintBackground(PaintEventArgs e)
    {
        if (Transparent)
        {
            base.OnPaintBackground(e);
            return;
        }

        e.Graphics.Clear(Ui.Window);
    }

    protected override void OnEnabledChanged(EventArgs e)
    {
        base.OnEnabledChanged(e);
        Invalidate();
    }

    protected override void OnGotFocus(EventArgs e)
    {
        base.OnGotFocus(e);
        Invalidate();
    }

    protected override void OnLostFocus(EventArgs e)
    {
        base.OnLostFocus(e);
        Invalidate();
    }
}

/// <summary>Tarjeta redondeada con la superficie de la paleta y su borde.</summary>
internal abstract class Card : PaintedControl
{
    protected override void OnPaintBackground(PaintEventArgs e)
    {
        e.Graphics.Clear(Ui.Window);
        var rectangle = new RectangleF(0.5f, 0.5f, Width - 1f, Height - 1f);
        Ui.FillRounded(e.Graphics, Ui.Surface, rectangle, Ui.S(10));
        Ui.StrokeRounded(e.Graphics, Ui.Line, rectangle, Ui.S(10));
    }
}

/// <summary>Estilos de botón de la ventana: como los «btn» del mockup.</summary>
internal enum ButtonKind
{
    Outline,
    Primary,
    Ghost,
    GhostDanger
}

/// <summary>Botón de texto con los estilos del mockup (contorno, primario, fantasma).</summary>
internal sealed class ActionButton : PaintedControl
{
    private bool _hover;
    private bool _pressed;

    public ActionButton(string text, ButtonKind kind = ButtonKind.Outline)
    {
        Text = text;
        Kind = kind;
        Height = Ui.S(32);
        Width = PreferredWidth;
        Cursor = Cursors.Hand;
        TabStop = true;
        AccessibleRole = AccessibleRole.PushButton;
        AccessibleName = text;
    }

    public ButtonKind Kind { get; set; }

    /// <summary>Cambia el texto y ajusta el ancho al nuevo texto.</summary>
    public void SetCaption(string text)
    {
        Text = text;
        AccessibleName = text;
        Width = PreferredWidth;
        Invalidate();
    }

    /// <summary>Ancho natural del texto más el relleno del estilo.</summary>
    public int PreferredWidth =>
        Ui.TextWidth(Text, Ui.Sans(13)) + Ui.S(Kind is ButtonKind.Ghost or ButtonKind.GhostDanger ? 16 : 30);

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

    protected override void OnEnabledChanged(EventArgs e)
    {
        base.OnEnabledChanged(e);
        Cursor = Enabled ? Cursors.Hand : Cursors.Default;
    }

    protected override void OnKeyDown(KeyEventArgs e)
    {
        if (Enabled && (e.KeyCode is Keys.Enter or Keys.Space))
        {
            OnClick(EventArgs.Empty);
            e.Handled = true;
        }

        base.OnKeyDown(e);
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        var graphics = e.Graphics;
        Ui.Quality(graphics);
        var rectangle = new RectangleF(0.5f, 0.5f, Width - 1f, Height - 1f);
        var radius = Ui.S(6);

        Color text;
        var fill = false;
        var outline = false;
        var fillColor = Ui.Hover;
        switch (Kind)
        {
            case ButtonKind.Primary:
                fillColor = _pressed
                    ? Ui.Mix(Ui.Accent, Color.Black, 0.14f)
                    : _hover ? Ui.Mix(Ui.Accent, Color.White, 0.08f) : Ui.Accent;
                fill = true;
                text = Color.White;
                break;
            case ButtonKind.Ghost:
                fillColor = _pressed ? Ui.Tint(Ui.Accent, 0.24f) : Ui.AccentSoft;
                fill = _hover || _pressed;
                text = Ui.Accent;
                break;
            case ButtonKind.GhostDanger:
                fillColor = _pressed ? Ui.Tint(Ui.Bad, 0.24f) : Ui.BadSoft;
                fill = _hover || _pressed;
                text = Ui.Bad;
                break;
            default:
                fillColor = _pressed ? Ui.Elevated : Ui.Hover;
                fill = _hover || _pressed;
                outline = true;
                text = Ui.Ink;
                break;
        }

        if (!Enabled)
        {
            text = Ui.Mix(text, Ui.Surface, 0.55f);
        }

        if (fill)
        {
            Ui.FillRounded(graphics, fillColor, rectangle, radius);
        }

        if (outline)
        {
            Ui.StrokeRounded(graphics, Ui.Line, rectangle, radius);
        }

        Ui.Text(
            graphics,
            Text,
            Ui.Sans(13),
            text,
            ClientRectangle,
            TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine | TextFormatFlags.NoPadding);

        if (Focused)
        {
            Ui.FocusRing(graphics, rectangle, radius, Kind == ButtonKind.Primary ? Color.White : Ui.Accent);
        }
    }

    protected override AccessibleObject CreateAccessibilityInstance() => new ActionButtonAccessibleObject(this);

    private sealed class ActionButtonAccessibleObject : ControlAccessibleObject
    {
        private readonly ActionButton _owner;

        public ActionButtonAccessibleObject(ActionButton owner)
            : base(owner)
        {
            _owner = owner;
        }

        public override string? DefaultAction => _owner.Enabled ? "Activar" : null;

        public override void DoDefaultAction()
        {
            if (_owner.Enabled)
            {
                _owner.OnClick(EventArgs.Empty);
            }
        }
    }
}

/// <summary>Interruptor de 40 × 20 con el estilo del mockup.</summary>
internal sealed class ToggleSwitch : PaintedControl
{
    private bool _checked;

    public ToggleSwitch()
    {
        Size = new Size(Ui.S(40), Ui.S(20));
        Cursor = Cursors.Hand;
        TabStop = true;
        AccessibleRole = AccessibleRole.CheckButton;
        AccessibleName = "Interruptor";
    }

    public bool Checked
    {
        get => _checked;
        set
        {
            if (_checked == value)
            {
                return;
            }

            _checked = value;
            Invalidate();
            if (IsHandleCreated)
            {
                AccessibilityNotifyClients(AccessibleEvents.StateChange, -1);
            }
        }
    }

    /// <summary>Se avisa solo cuando el usuario lo cambia, no al poner el valor desde código.</summary>
    public event EventHandler? Toggled;

    protected override void OnClick(EventArgs e)
    {
        if (!Enabled)
        {
            return;
        }

        PerformToggle();
        base.OnClick(e);
    }

    private void PerformToggle()
    {
        Checked = !Checked;
        Toggled?.Invoke(this, EventArgs.Empty);
    }

    protected override void OnKeyDown(KeyEventArgs e)
    {
        if (e.KeyCode is Keys.Space or Keys.Enter)
        {
            OnClick(EventArgs.Empty);
            e.Handled = true;
        }

        base.OnKeyDown(e);
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        var graphics = e.Graphics;
        Ui.Quality(graphics);
        var rectangle = new RectangleF(0.5f, 0.5f, Width - 1f, Height - 1f);
        var radius = Height / 2f;
        var knob = Height - Ui.S(8);
        if (Checked)
        {
            Ui.FillRounded(graphics, Enabled ? Ui.Accent : Ui.Mix(Ui.Accent, Ui.Surface, 0.5f), rectangle, radius);
        }
        else
        {
            Ui.StrokeRounded(graphics, Ui.Ink3, rectangle, radius);
        }

        var x = Checked ? Width - knob - Ui.S(4) : Ui.S(4);
        using var brush = new SolidBrush(Checked ? Color.White : Ui.Ink2);
        graphics.FillEllipse(brush, x, (Height - knob) / 2f, knob, knob);

        if (Focused)
        {
            Ui.FocusRing(graphics, rectangle, radius, Checked ? Color.White : Ui.Accent);
        }
    }

    protected override AccessibleObject CreateAccessibilityInstance() => new ToggleSwitchAccessibleObject(this);

    private sealed class ToggleSwitchAccessibleObject : ControlAccessibleObject
    {
        private readonly ToggleSwitch _owner;

        public ToggleSwitchAccessibleObject(ToggleSwitch owner)
            : base(owner)
        {
            _owner = owner;
        }

        public override AccessibleStates State
        {
            get
            {
                var state = base.State;
                if (_owner.Checked)
                {
                    state |= AccessibleStates.Checked;
                }

                return state;
            }
        }

        public override string? DefaultAction => _owner.Enabled ? "Cambiar" : null;

        public override void DoDefaultAction()
        {
            if (_owner.Enabled)
            {
                _owner.PerformToggle();
            }
        }
    }
}

/// <summary>Píldora de filtro (Todo, Reproducción…): seleccionada en tinta sólida.</summary>
internal sealed class FilterPill : PaintedControl
{
    private bool _selected;
    private bool _hover;

    public FilterPill(string text)
    {
        Text = text;
        Height = Ui.S(28);
        Width = PreferredWidth;
        Cursor = Cursors.Hand;
        TabStop = true;
        AccessibleRole = AccessibleRole.RadioButton;
        AccessibleName = text;
    }

    public bool Selected
    {
        get => _selected;
        set
        {
            _selected = value;
            Invalidate();
            if (IsHandleCreated)
            {
                AccessibilityNotifyClients(AccessibleEvents.StateChange, -1);
            }
        }
    }

    public int PreferredWidth => Ui.TextWidth(Text, Ui.Sans(12.5f)) + Ui.S(24);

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
        Invalidate();
    }

    protected override void OnKeyDown(KeyEventArgs e)
    {
        if (e.KeyCode is Keys.Space or Keys.Enter)
        {
            OnClick(EventArgs.Empty);
            e.Handled = true;
        }

        base.OnKeyDown(e);
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        var graphics = e.Graphics;
        Ui.Quality(graphics);
        var rectangle = new RectangleF(0.5f, 0.5f, Width - 1f, Height - 1f);
        var radius = Height / 2f;
        Color text;
        if (Selected)
        {
            Ui.FillRounded(graphics, Ui.Ink, rectangle, radius);
            text = Ui.Surface;
        }
        else
        {
            Ui.FillRounded(graphics, Ui.Surface, rectangle, radius);
            Ui.StrokeRounded(graphics, Ui.Line, rectangle, radius);
            text = _hover ? Ui.Ink : Ui.Ink2;
        }

        Ui.Text(
            graphics,
            Text,
            Ui.Sans(12.5f),
            text,
            ClientRectangle,
            TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine | TextFormatFlags.NoPadding);

        if (Focused)
        {
            Ui.FocusRing(graphics, rectangle, radius, Selected ? Ui.Surface : Ui.Accent);
        }
    }

    protected override AccessibleObject CreateAccessibilityInstance() => new FilterPillAccessibleObject(this);

    private sealed class FilterPillAccessibleObject : ControlAccessibleObject
    {
        private readonly FilterPill _owner;

        public FilterPillAccessibleObject(FilterPill owner)
            : base(owner)
        {
            _owner = owner;
        }

        public override AccessibleStates State
        {
            get
            {
                var state = base.State;
                if (_owner.Selected)
                {
                    state |= AccessibleStates.Checked;
                }

                return state;
            }
        }

        public override string? DefaultAction => "Seleccionar";

        public override void DoDefaultAction() => _owner.OnClick(EventArgs.Empty);
    }
}

/// <summary>Botón redondo de encendido: verde con halo cuando el servidor comparte.</summary>
internal sealed class PowerButton : PaintedControl
{
    private bool _on;
    private bool _hover;
    private bool _pressed;

    public PowerButton()
    {
        Size = new Size(Ui.S(76), Ui.S(76));
        Cursor = Cursors.Hand;
        TabStop = true;
        AccessibleRole = AccessibleRole.PushButton;
        AccessibleName = "Iniciar servidor";
        AccessibleDescription = "Comparte o detiene el servidor DLNA en la red local.";
    }

    public bool On
    {
        get => _on;
        set
        {
            _on = value;
            Invalidate();
            AccessibleName = On ? "Detener servidor" : "Iniciar servidor";
            if (IsHandleCreated)
            {
                AccessibilityNotifyClients(AccessibleEvents.NameChange, -1);
            }
        }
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

    protected override void OnEnabledChanged(EventArgs e)
    {
        base.OnEnabledChanged(e);
        Cursor = Enabled ? Cursors.Hand : Cursors.Default;
    }

    protected override void OnKeyDown(KeyEventArgs e)
    {
        if (Enabled && (e.KeyCode is Keys.Space or Keys.Enter))
        {
            OnClick(EventArgs.Empty);
            e.Handled = true;
        }

        base.OnKeyDown(e);
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        var graphics = e.Graphics;
        Ui.Quality(graphics);
        var halo = Ui.S(76);
        var body = Ui.S(64);
        var haloRect = new RectangleF((Width - halo) / 2f, (Height - halo) / 2f, halo, halo);
        var bodyRect = new RectangleF((Width - body) / 2f, (Height - body) / 2f, body, body);
        if (On)
        {
            using var haloBrush = new SolidBrush(Ui.OkSoft);
            graphics.FillEllipse(haloBrush, haloRect);
        }

        var fill = On
            ? (_pressed ? Ui.Mix(Ui.Ok, Color.Black, 0.14f) : Ui.Ok)
            : (_pressed ? Ui.Elevated : _hover ? Ui.Mix(Ui.Hover, Ui.Ink3, 0.2f) : Ui.Hover);
        using (var bodyBrush = new SolidBrush(fill))
        {
            graphics.FillEllipse(bodyBrush, bodyRect);
        }

        if (Focused)
        {
            Ui.FocusRing(graphics, bodyRect, body / 2f, On ? Color.White : Ui.Ink);
        }

        var icon = Ui.S(26);
        Ui.Icon(
            graphics,
            UiIcon.Power,
            new Rectangle((Width - icon) / 2, (Height - icon) / 2, icon, icon),
            On ? Color.White : Ui.Ink3);
    }

    protected override AccessibleObject CreateAccessibilityInstance() => new PowerButtonAccessibleObject(this);

    private sealed class PowerButtonAccessibleObject : ControlAccessibleObject
    {
        private readonly PowerButton _owner;

        public PowerButtonAccessibleObject(PowerButton owner)
            : base(owner)
        {
            _owner = owner;
        }

        public override string? DefaultAction => "Activar";

        public override void DoDefaultAction()
        {
            if (_owner.Enabled)
            {
                _owner.OnClick(EventArgs.Empty);
            }
        }
    }
}

/// <summary>Dirección en un recuadro monoespaciado.</summary>
internal sealed class CodeBox : PaintedControl
{
    public CodeBox(string text)
    {
        Text = text;
        Height = Ui.S(26);
        Width = PreferredWidth;
    }

    public int PreferredWidth => Ui.TextWidth(Text, Ui.Mono(12.5f)) + Ui.S(18);

    public void SetText(string text)
    {
        Text = text;
        Width = PreferredWidth;
        Invalidate();
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        var graphics = e.Graphics;
        Ui.Quality(graphics);
        var rectangle = new RectangleF(0.5f, 0.5f, Width - 1f, Height - 1f);
        Ui.FillRounded(graphics, Ui.Window, rectangle, Ui.S(5));
        Ui.StrokeRounded(graphics, Ui.Line, rectangle, Ui.S(5));
        Ui.Text(
            graphics,
            Text,
            Ui.Mono(12.5f),
            Enabled ? Ui.Ink : Ui.Ink3,
            ClientRectangle,
            TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine | TextFormatFlags.NoPadding);
    }
}

/// <summary>
/// Campo de texto de una línea con la superficie y el foco de la app. Usa RichTextBox por dentro
/// porque el TextBox nativo ignora la paleta clara cuando Windows está en modo oscuro. Admite
/// marcador de posición, el mismo nombre accesible que la fila que lo describe y un modo sin marco
/// para el buscador de comandos.
/// </summary>
internal sealed class UiTextBox : PaintedControl
{
    private readonly RichTextBox _edit = new();
    private readonly Label _placeholder = new();
    private bool _seamless;

    public UiTextBox()
    {
        SetStyle(ControlStyles.Selectable, false);
        TabStop = false;
        Transparent = true;
        Height = Ui.S(30);
        base.Font = Ui.Sans(13);
        AccessibleRole = AccessibleRole.Grouping;

        _edit.BorderStyle = BorderStyle.None;
        _edit.Multiline = false;
        _edit.DetectUrls = false;
        _edit.ScrollBars = RichTextBoxScrollBars.None;
        _edit.WordWrap = false;
        _edit.AutoSize = false;
        _edit.ShortcutsEnabled = true;
        _edit.TabStop = true;
        _edit.Font = Ui.Sans(13);
        _edit.AccessibleRole = AccessibleRole.Text;

        _placeholder.AutoSize = false;
        _placeholder.TabStop = false;
        _placeholder.UseMnemonic = false;
        _placeholder.TextAlign = ContentAlignment.MiddleLeft;
        _placeholder.AutoEllipsis = true;
        _placeholder.Cursor = Cursors.IBeam;
        _placeholder.Font = Ui.Sans(13);
        _placeholder.Visible = false;
        _placeholder.Click += (_, _) => _edit.Focus();

        Controls.Add(_edit);
        Controls.Add(_placeholder);
        _placeholder.BringToFront();
        _edit.TextChanged += (_, e) =>
        {
            UpdatePlaceholder();
            TextChanged?.Invoke(this, e);
        };
        _edit.KeyDown += (_, e) =>
        {
            if (e.KeyCode == Keys.Enter)
            {
                e.SuppressKeyPress = true;
            }

            KeyDown?.Invoke(this, e);
        };
        _edit.Enter += (_, e) =>
        {
            UpdatePlaceholder();
            Invalidate();
            Enter?.Invoke(this, e);
        };
        _edit.Leave += (_, e) =>
        {
            UpdatePlaceholder();
            Invalidate();
            Leave?.Invoke(this, e);
        };
        _edit.GotFocus += (_, _) => Invalidate();
        _edit.LostFocus += (_, _) => Invalidate();
        ApplyTheme();
    }

    public new string Text
    {
        get => _edit.Text;
        set => _edit.Text = value;
    }

    public int TextLength => _edit.TextLength;

    public int SelectionStart
    {
        get => _edit.SelectionStart;
        set => _edit.SelectionStart = value;
    }

    public new bool Focused => _edit.Focused;

    public new Font Font
    {
        get => base.Font;
        set
        {
            base.Font = value;
            _edit.Font = value;
            _placeholder.Font = value;
            LayoutEdit();
            Invalidate();
        }
    }

    /// <summary>Sin marco ni relleno propio, para incrustarlo en el buscador de comandos.</summary>
    public bool Seamless
    {
        get => _seamless;
        set
        {
            _seamless = value;
            ApplyTheme();
        }
    }

    public string PlaceholderText
    {
        get => _placeholder.Text;
        set
        {
            _placeholder.Text = value ?? string.Empty;
            UpdatePlaceholder();
        }
    }

    public new event EventHandler? TextChanged;

    public new event KeyEventHandler? KeyDown;

    public new event EventHandler? Enter;

    public new event EventHandler? Leave;

    public void SetAccessibility(string name, string? description = null)
    {
        AccessibleName = name;
        _edit.AccessibleName = name;
        if (!string.IsNullOrWhiteSpace(description))
        {
            AccessibleDescription = description;
            _edit.AccessibleDescription = description;
        }
    }

    public void ApplyTheme()
    {
        var fill = Seamless ? Ui.Surface : Ui.Window;
        _edit.BackColor = fill;
        _edit.ForeColor = Ui.Ink;
        _placeholder.BackColor = fill;
        _placeholder.ForeColor = Ui.Ink2;
        _edit.Font = Font;
        _placeholder.Font = Font;
        LayoutEdit();
        Invalidate();
    }

    public new bool Focus() => _edit.Focus();

    protected override void OnEnabledChanged(EventArgs e)
    {
        base.OnEnabledChanged(e);
        _edit.Enabled = Enabled;
        _placeholder.Enabled = Enabled;
        UpdatePlaceholder();
        Invalidate();
    }

    protected override void OnMouseDown(MouseEventArgs e)
    {
        base.OnMouseDown(e);
        if (e.Button == MouseButtons.Left && Enabled)
        {
            _edit.Focus();
        }
    }

    protected override void OnLayout(LayoutEventArgs levent)
    {
        base.OnLayout(levent);
        LayoutEdit();
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        if (Seamless)
        {
            return;
        }

        var graphics = e.Graphics;
        Ui.Quality(graphics);
        var rectangle = new RectangleF(0.5f, 0.5f, Width - 1f, Height - 1f);
        Ui.FillRounded(graphics, Ui.Window, rectangle, Ui.S(5));
        Ui.StrokeRounded(graphics, Ui.Line, rectangle, Ui.S(5));
        if (_edit.Focused)
        {
            Ui.FocusRing(graphics, rectangle, Ui.S(5), Ui.Accent);
        }
    }

    private void LayoutEdit()
    {
        if (Width <= 0 || Height <= 0)
        {
            return;
        }

        var margin = Seamless ? 0 : Ui.S(9);
        var editHeight = Math.Max(Ui.S(16), Math.Min(Height - Ui.S(2), Font.Height + Ui.S(2)));
        var editY = (Height - editHeight) / 2;
        _edit.SetBounds(margin, editY, Math.Max(1, Width - margin * 2), editHeight);
        // Dos píxeles a la derecha dejan ver el cursor cuando el campo está vacío y enfocado.
        _placeholder.SetBounds(margin + Ui.S(2), editY, Math.Max(1, Width - margin * 2 - Ui.S(3)), editHeight);
    }

    private void UpdatePlaceholder()
    {
        _placeholder.Visible = Enabled
            && _edit.TextLength == 0
            && _placeholder.Text.Length > 0;
    }
}

/// <summary>
/// Aviso breve abajo al centro. Se lee con calma: pausa mientras el puntero está encima,
/// se descarta con un clic, entra y sale con un desplazamiento corto y se anuncia como alerta.
/// </summary>
internal sealed class Toast : PaintedControl
{
    internal const int DefaultDurationMs = 2600;
    private const int PillHeight = 34;
    private const int Slide = 6;
    private const int EnterMs = 150;
    private const int ExitMs = 130;

    private readonly System.Windows.Forms.Timer _timer = new() { Interval = 15 };
    private ToastPhase _phase = ToastPhase.Hidden;
    private long _phaseStarted;
    private long _lastTick;
    private int _remaining = DefaultDurationMs;
    private bool _hover;

    public Toast()
    {
        Transparent = true;
        Height = Ui.S(PillHeight + Slide);
        Visible = false;
        TabStop = false;
        AccessibleRole = AccessibleRole.Alert;
        AccessibleDescription = "Aviso de VibeDLNA. Pulsa para ocultarlo.";
        _timer.Tick += (_, _) => Tick();
    }

    /// <summary>Muestra el texto y devuelve el ancho que ocupa, para centrarlo.</summary>
    public int Show(string text)
    {
        Text = text;
        AccessibleName = text;
        Width = Ui.TextWidth(text, Ui.Sans(13)) + Ui.S(40);
        Height = Ui.S(PillHeight + Slide);
        Visible = true;
        BringToFront();
        _hover = false;
        _remaining = DefaultDurationMs;
        BeginPhase(Ui.MotionEnabled ? ToastPhase.Entering : ToastPhase.Visible);
        _timer.Start();
        Invalidate();
        if (IsHandleCreated)
        {
            AccessibilityNotifyClients(AccessibleEvents.NameChange, -1);
        }

        return Width;
    }

    /// <summary>Oculta el aviso de inmediato, sin animación de salida.</summary>
    public void Dismiss()
    {
        if (!Visible)
        {
            return;
        }

        if (!Ui.MotionEnabled || _phase is ToastPhase.Leaving or ToastPhase.Hidden)
        {
            HideNow();
            return;
        }

        BeginPhase(ToastPhase.Leaving);
        _timer.Start();
        Invalidate();
    }

    protected override void OnMouseEnter(EventArgs e)
    {
        base.OnMouseEnter(e);
        _hover = true;
        _lastTick = Environment.TickCount64;
    }

    protected override void OnMouseLeave(EventArgs e)
    {
        base.OnMouseLeave(e);
        _hover = false;
        _lastTick = Environment.TickCount64;
    }

    protected override void OnClick(EventArgs e)
    {
        base.OnClick(e);
        Dismiss();
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        var graphics = e.Graphics;
        Ui.Quality(graphics);
        var now = Environment.TickCount64;
        var offset = 0f;
        if (_phase == ToastPhase.Entering)
        {
            var progress = Math.Clamp((now - _phaseStarted) / (double)EnterMs, 0d, 1d);
            offset = (float)((1d - Ui.EaseOutCubic(progress)) * Ui.S(Slide));
        }
        else if (_phase == ToastPhase.Leaving)
        {
            var progress = Math.Clamp((now - _phaseStarted) / (double)ExitMs, 0d, 1d);
            offset = (float)(Ui.EaseOutCubic(progress) * Ui.S(Slide));
        }

        var pill = new RectangleF(Ui.S(4), offset, Width - Ui.S(8), Ui.S(PillHeight));
        Ui.FillRounded(graphics, Ui.Ink, pill, pill.Height / 2f);
        Ui.Text(
            graphics,
            Text,
            Ui.Sans(13),
            Ui.Surface,
            Rectangle.Round(pill),
            TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine | TextFormatFlags.NoPadding);
    }

    protected override AccessibleObject CreateAccessibilityInstance() => new ToastAccessibleObject(this);

    private void Tick()
    {
        var now = Environment.TickCount64;
        switch (_phase)
        {
            case ToastPhase.Entering:
                if (now - _phaseStarted >= EnterMs)
                {
                    BeginPhase(ToastPhase.Visible);
                    _remaining = DefaultDurationMs;
                    _lastTick = now;
                }

                Invalidate();
                break;

            case ToastPhase.Visible:
                if (!_hover)
                {
                    _remaining -= (int)Math.Min(now - _lastTick, 100);
                }

                _lastTick = now;
                if (_remaining <= 0)
                {
                    Dismiss();
                }

                break;

            case ToastPhase.Leaving:
                if (now - _phaseStarted >= ExitMs)
                {
                    HideNow();
                }
                else
                {
                    Invalidate();
                }

                break;
        }
    }

    private void BeginPhase(ToastPhase phase)
    {
        _phase = phase;
        _phaseStarted = Environment.TickCount64;
        _lastTick = _phaseStarted;
    }

    private void HideNow()
    {
        _timer.Stop();
        _phase = ToastPhase.Hidden;
        _hover = false;
        Visible = false;
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing)
        {
            _timer.Dispose();
        }

        base.Dispose(disposing);
    }

    private enum ToastPhase
    {
        Hidden,
        Entering,
        Visible,
        Leaving
    }

    private sealed class ToastAccessibleObject : ControlAccessibleObject
    {
        private readonly Toast _owner;

        public ToastAccessibleObject(Toast owner)
            : base(owner)
        {
            _owner = owner;
        }

        public override string? DefaultAction => "Ocultar";

        public override void DoDefaultAction() => _owner.Dismiss();
    }
}
