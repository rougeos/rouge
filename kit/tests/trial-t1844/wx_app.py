# A window of wxWidgets that says how far its content is, in its own points, ten times a second.
import sys, wx, wx.dataview as dv
kind = sys.argv[1]
app = wx.App(); f = wx.Frame(None, title="wx " + kind, size=(500, 420))
if kind == "window":     # wxScrolledWindow, as an app's own drawing is: a line is what the app says, here 10
    w = wx.ScrolledWindow(f); w.SetScrollRate(10, 10); w.SetVirtualSize((400, 60000)); w.Scroll(0, 2000); where = lambda: w.GetViewStart()[1] * 10
elif kind == "list":     # wxListCtrl: wxWidgets draws it
    w = wx.ListCtrl(f, style=wx.LC_REPORT); w.AppendColumn("a", width=300); [w.InsertItem(i, f"row {i}") for i in range(3000)]
    w.EnsureVisible(1500); where = lambda: w.GetTopItem() * w.GetItemRect(w.GetTopItem()).height
elif kind == "data":     # wxDataViewListCtrl: GTK's own tree view
    w = dv.DataViewListCtrl(f); w.AppendTextColumn("a", width=300); [w.AppendItem([f"row {i}"]) for i in range(3000)]
    w.EnsureVisible(w.RowToItem(1500)); where = lambda: w.ItemToRow(w.GetTopItem()) * w.GetItemRect(w.GetTopItem()).height
elif kind == "wheel":    # an app that draws and scrolls by itself: the turns it is told, 120 a click
    w = wx.Panel(f); total = [0]; w.Bind(wx.EVT_MOUSEWHEEL, lambda e: total.__setitem__(0, total[0] - e.GetWheelRotation())); where = lambda: total[0]
elif kind == "stc":      # wxStyledTextCtrl: an editor that scrolls by whole lines from those turns
    import wx.stc; w = wx.stc.StyledTextCtrl(f); w.SetText("\n".join(f"line {i}" for i in range(9000))); w.ScrollToLine(3000); where = lambda: w.GetFirstVisibleLine() * w.TextHeight(0)
elif kind == "text":     # wxTextCtrl: GTK's own text view
    w = wx.TextCtrl(f, value="\n".join(f"line {i}" for i in range(3000)), style=wx.TE_MULTILINE); w.ShowPosition(w.GetLastPosition() // 2)
    where = lambda: -w.PositionToCoords(0).y if w.PositionToCoords(0) != wx.DefaultPosition else -1
t = wx.Timer(f); f.Bind(wx.EVT_TIMER, lambda e: print("at", where(), flush=True), t); t.Start(100)
print("wx", wx.version(), flush=True); f.Show(); app.MainLoop()
