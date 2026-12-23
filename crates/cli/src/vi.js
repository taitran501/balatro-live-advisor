// The page in Vietnamese. The engine and ui.html stay in English (the page's logic reads some of
// those words), and this only rewrites what's on screen: text nodes and `title` tooltips.
//
// 1. A line known word for word (EXACT, and the bosses' effects in the game's own words).
// 2. Names → the ones the player's own game shows (/api/names). Each becomes one private-use
//    character first, so a rule can say {N} for "a name" and no rule touches a name's words.
// 3. A rule for the whole piece (RULES), else word groups inside it (WORDS).
// A text nothing matches stays in English.

// The language chosen on the page; until one is, Vietnamese for a system set to it or in Vietnam
const VI_ON = (() => {
  try {
    const chosen = localStorage.getItem("lang");
    if (chosen) return chosen === "vi";
  } catch (e) {}
  return navigator.languages.some((l) => l.startsWith("vi")) || /Saigon|Ho_Chi_Minh/.test(Intl.DateTimeFormat().resolvedOptions().timeZone);
})();

function switchLanguage() {
  try { localStorage.setItem("lang", VI_ON ? "en" : "vi"); } catch (e) {}
  location.reload();
}

const EXACT = new Map(Object.entries({
  // the small view
  "Play the blind": "Đánh blind", "Skip the blind": "Bỏ qua blind", "Cash out": "Nhận tiền",
  "Buy and use": "Mua rồi dùng ngay", "Move": "Chuyển",
  "Small view": "Thu gọn", "Details": "Chi tiết", "Thinking…": "Đang tính…", "Working it out…": "Đang tính…", "Starting…": "Đang mở…",
  "Play": "Đánh", "Discard": "Bỏ", "Buy": "Mua", "Sell": "Bán", "Use": "Dùng", "Pick": "Chọn", "Skip": "Bỏ qua", "Take": "Nhận", "first": "trước",
  "Take everything free": "Lấy hết đồ $0", "Free, take these too:": "Miễn phí, lấy luôn:", "Open": "Mở",
  "Build": "Lối chơi","Look for": "Tìm mua", "Switch to": "Chuyển sang", "if you find": "nếu gặp",
  "keep one suit, discard the rest": "gom một chất, bỏ lá khác chất",
  "keep cards of the same rank, discard the single ones": "giữ các lá trùng số, bỏ lá lẻ",
  "keep cards in a row, discard the rest": "giữ các lá liền số, bỏ lá rời",
  "play few cards, keep the strong ones in your hand": "đánh ít lá, giữ lá mạnh trên tay",
  "play J, Q and K": "đánh J, Q, K", "play few cards at a time": "mỗi lần đánh ít lá",
  "play the ranks your jokers reward": "đánh các số mà joker của bạn cộng điểm",
  "use it now": "dùng ngay", "use it now on": "dùng ngay lên", "use it now, it becomes": "dùng ngay, sẽ thành",
  "(the left one becomes the right one)": "(lá trái biến thành lá phải)",
  "keep it: Observatory makes it stronger held": "cứ giữ, để trong ô mới được tăng điểm",
  "keep it for a better hand": "giữ lại, chờ tay bài hợp hơn", "keep it for now": "tạm giữ lại",
  "little use for this build: sell it if you need the slot": "ít hợp lối chơi này, cần ô trống thì bán",
  "use it in the next blind, once you see your hand": "để vào ván tới, thấy bài trên tay rồi dùng",
  "use it right after your next good tarot or planet: it copies that one": "dùng ngay sau lá tarot hoặc hành tinh tốt kế tiếp, nó chép lại lá đó",
  "use it once you have $20": "chờ có đủ $20 rồi dùng", "use the other cards first: it needs two free slots": "dùng các thẻ khác trước, lá này cần hai ô trống",
  "sell a weak joker first, then use it": "bán một joker yếu trước rồi dùng", "use it when you're nearly out of money": "dùng khi gần hết tiền",
  "use it once you have a joker": "có joker rồi hãy dùng", "working out if it's worth using": "đang xem có đáng dùng không",
  "keep it until your jokers sell for more": "giữ đến khi joker bán được giá hơn",
  "Nothing to buy yet": "Chưa có gì đáng mua", "Still checking the packs and a reroll…": "Đang xem thêm các gói và đổi mới…",
  "Still checking whether to skip it…": "Đang xem có nên bỏ qua không…",
  "Next round": "Sang vòng kế tiếp", "Reroll the shop": "Đổi mới cửa hàng", "Skip the pack": "Bỏ qua gói", "Reroll the boss": "Đổi boss khác",
  "Set your jokers:": "Xếp joker:", "Put them left to right in this order": "Xếp các lá từ trái sang phải theo thứ tự này",
  "Looking good": "Đang ổn", "It's tight": "Hơi căng", "In danger": "Nguy hiểm", "or:": "hoặc:", "then": "rồi", "Keep": "Giữ", "Use it when you own just one good joker": "Dùng khi bạn chỉ có đúng 1 joker ngon", "undo": "hoàn tác", "Done, what next?": "Đã mua, tiếp theo?",
  "It tries again on the next save.": "Sẽ thử lại ở lần lưu kế tiếp.",
  "Skipping for": "Bỏ qua lấy", "is as good": "cũng tốt ngang", "Better than skipping for": "Lợi hơn bỏ qua để lấy", "Skipping gives": "Bỏ qua được", "can't tell its worth": "app chưa tính được có lợi không",
  "Carry on": "Cứ chơi tiếp", "Advice comes with the next screen": "Màn kế tiếp sẽ có lời khuyên", "Pick a card": "Chọn trong gói",
  "The game hasn't saved what's in this pack, so there's no advice here": "Game chưa lưu các lá trong gói này nên chưa khuyên được",
  "No run yet": "Chưa có ván nào", "No advice for this moment": "Chưa khuyên được lúc này",
  "Advisor closed": "Trợ lý đã tắt", "Open the app again.": "Hãy mở lại app.",
  // header and status
  "BALATRO ADVISOR": "TRỢ LÝ BALATRO", "Balatro Advisor": "Trợ lý Balatro",
  "connecting…": "đang kết nối…", "Waiting for the first analysis…": "Đang chờ phân tích lần đầu…",
  "analysing…": "đang phân tích…", "advisor not running": "trợ lý đã tắt, hãy mở lại app",
  "live from the game": "đang đọc trực tiếp từ game",
  "reading checkpoint saves (live mod not active)": "đang đọc file save của game",
  "let it finish": "chạy tới cùng",
  "Work it out with no time limit (a newer state from the game still stops it)": "Tính không giới hạn thời gian (vẫn dừng khi game có diễn biến mới)",
  "⚠ snapshot": "⚠ bản lưu",
  "Saved the moment a pack was opened: its contents are not in the save.": "Game lưu đúng lúc mở gói: các lá trong gói chưa có trong bản lưu.",
  "Saved on entering the shop (or the last reroll). Anything bought, sold or used since then is not reflected: shop cards may be gone, money and jokers may differ.": "Game lưu lúc vào cửa hàng (hoặc lần đổi mới gần nhất). Những gì bạn mua, bán hay dùng sau đó chưa được tính: thẻ trong cửa hàng, tiền và joker có thể đã khác.",
  "Saved at the start of this hand or after the last discard. Consumables used since then are not reflected.": "Game lưu ở đầu lượt này hoặc sau lần bỏ bài gần nhất. Vật phẩm tiêu hao dùng sau đó chưa được tính.",
  "Saved on reaching blind select. A pack opened from a skip tag is not in the save.": "Game lưu lúc tới màn chọn Thử Thách. Gói mở từ nhãn bỏ qua chưa có trong bản lưu.",
  // screens
  "Selecting Hand": "Đang chọn bài", "Hand Played": "Đang đánh bài", "Draw To Hand": "Đang rút bài", "Game Over": "Hết ván",
  "Shop": "Cửa hàng", "Play Tarot": "Đang dùng Tarot", "Blind Select": "Chọn Thử Thách", "Round Eval": "Tổng kết vòng",
  "Tarot Pack": "Gói Tarot", "Planet Pack": "Gói Thiên Thể", "Menu": "Menu", "New Round": "Vòng mới",
  "White": "Stake Trắng", "Red": "Stake Đỏ", "Green": "Stake Lục", "Black": "Stake Đen", "Blue": "Stake Lam", "Purple": "Stake Tím", "Orange": "Stake Cam", "Gold": "Stake Vàng",
  "Common": "Thường", "Uncommon": "Hiếm", "Rare": "Quý", "Legendary": "Huyền Thoại",
  // rounds
  "Small": "Cược Nhỏ", "Big": "Cược Lớn", "This blind": "Thử Thách này", "Skipped": "Đã bỏ qua", "in progress": "đang chơi",
  "rough: go by Best play": "ước lượng thô, hãy theo mục Nước đi tốt nhất",
  "This % is the simulated player playing on from your hand and draw pile. Best play's % is with its move made first, so it's the closer one for this hand.": "% này là người chơi mô phỏng tự chơi tiếp từ bài trên tay và chồng rút của bạn. % ở mục Nước đi tốt nhất tính sau khi đã đi nước đó nên sát hơn cho lượt này.",
  "Mr. Bones saves one lost round if you reach 25% of the blind, then he's gone": "Mr. Bones cứu một vòng thua nếu bạn đạt 25% mục tiêu, rồi biến mất",
  "skip or play: advice once it's next": "chơi hay bỏ qua: sẽ khuyên khi tới lượt Thử Thách này",
  "⏳ skip or play: still working out": "⏳ chơi hay bỏ qua: đang tính",
  "skip or play: advice once the pack is closed": "chơi hay bỏ qua: sẽ khuyên khi đóng gói",
  "no advice on skipping here": "chưa có lời khuyên bỏ qua ở đây",
  "Play it": "Nên chơi", "Skip it": "Nên bỏ qua", "Close call: play or skip": "Ngang nhau: chơi hay bỏ qua đều được",
  "No advice: tag's effect not modelled": "Không khuyên được: hiệu ứng của nhãn chưa được mô phỏng",
  "After this shop:": "Sau cửa hàng này:", "Skip tag:": "Nhãn khi bỏ qua:",
  // skip tags
  "next shop joker becomes Polychrome (×1.5 mult) and free": "joker kế tiếp trong cửa hàng thành Đa Sắc (×1.5 Điểm Nhân) và miễn phí",
  "next shop joker becomes Holographic (+10 mult) and free": "joker kế tiếp trong cửa hàng thành Óng Ánh (+10 Điểm Nhân) và miễn phí",
  "next shop joker becomes Foil (+50 chips) and free": "joker kế tiếp trong cửa hàng thành Tráng Bạc (+50 Chip) và miễn phí",
  "next shop joker becomes Negative (+1 slot) and free": "joker kế tiếp trong cửa hàng thành Âm Bản (+1 ô) và miễn phí",
  "+$25 after the next boss": "+$25 sau khi hạ boss kế tiếp", "rerolls start at $0 in the next shop": "đổi mới bắt đầu từ $0 ở cửa hàng kế tiếp",
  "next shop's cards and packs are free": "thẻ và gói ở cửa hàng kế tiếp miễn phí", "+3 hand size next round": "+3 bài trên tay ở vòng kế tiếp",
  "copies the next tag you take": "sao chép nhãn kế tiếp bạn nhận", "rerolls the boss blind": "đổi boss khác",
  "adds a voucher to the next shop": "thêm một voucher vào cửa hàng kế tiếp",
  "+$1 per hand played this run": "+$1 mỗi lượt đã đánh trong ván này", "+$1 per unused discard this run": "+$1 mỗi lượt bỏ chưa dùng trong ván này", "+$5 per blind skipped this run": "+$5 mỗi Thử Thách đã bỏ qua trong ván này",
  "free Mega Arcana pack": "miễn phí một gói Mega Arcana", "free Mega Celestial pack": "miễn phí một gói Mega Thiên Thể", "free Spectral pack": "miễn phí một gói Quang Phổ", "free Mega Standard pack": "miễn phí một gói Mega bài thường",
  "free Rare joker in the next shop": "một joker Quý miễn phí ở cửa hàng kế tiếp", "free Uncommon joker in the next shop": "một joker Hiếm miễn phí ở cửa hàng kế tiếp",
  "Mega Buffoon pack (4 jokers, pick 2)": "gói Mega Buffoon (4 joker, chọn 2)", "2 free Common jokers": "2 joker Thường miễn phí",
  "Needs free joker slots": "Cần còn ô joker trống", "Applied immediately on skip": "Có hiệu lực ngay khi bỏ qua",
  "Value depends on which joker the next shop shows": "Giá trị tuỳ vào joker xuất hiện ở cửa hàng kế tiếp",
  "Chance at least one of the 4 reaches your target": "Khả năng ít nhất một trong 4 lá đạt mục tiêu của bạn",
  "Chance the free Rare is one of the jokers that reach your target": "Khả năng joker Quý miễn phí nằm trong số joker đạt mục tiêu của bạn",
  "Chance the free Uncommon is one of the jokers that reach your target": "Khả năng joker Hiếm miễn phí nằm trong số joker đạt mục tiêu của bạn",
  // boss reroll
  "close call": "ngang nhau", "wait until the boss is next": "chờ tới lượt boss hãy tính", "Reroll Boss ($10):": "Đổi boss ($10):",
  // jokers
  "share of best-hand score": "tỉ lệ đóng góp vào điểm tay bài tốt nhất", "win chance now → without it": "khả năng thắng hiện tại → nếu thiếu nó",
  "No jokers yet.": "Chưa có joker nào.", "without it:": "nếu thiếu:", "No direct score": "Không trực tiếp ghi điểm", "No Gold sticker yet": "Chưa có sticker Vàng",
  "scoring": "ghi điểm", "retrigger": "kích hoạt lại", "rule": "đổi luật", "scaling": "tăng dần", "economy": "kinh tế", "survival": "cứu thua", "utility": "tiện ích",
  "eternal": "vĩnh hằng", "debuffed": "suy yếu", "rental $3": "tiền thuê $3", "poly": "đa sắc", "foil": "tráng bạc", "holo": "óng ánh", "negative": "âm bản",
  "Debuffed after this many more rounds": "Bị suy yếu sau ngần này vòng nữa", "Costs $3 at the end of every round": "Tốn $3 cuối mỗi vòng",
  "Better order:": "Nên xếp lại:", "Order is already the best found.": "Thứ tự hiện tại đã tốt nhất.", "Your order now is best between hands": "Thứ tự hiện tại tốt nhất giữa các lượt",
  "this hand: see Best play": "lượt này: xem Nước đi tốt nhất",
  "Best play scores its play with a different order for this hand only: set it before playing (Best play's “Before playing, set jokers”), then back to your order now": "Nước đi tốt nhất dùng thứ tự joker khác, chỉ cho lượt này: xếp lại trước khi đánh, rồi trả về thứ tự hiện tại",
  "Hands that score your points": "Tay bài đang mang điểm về cho bạn",
  "Builds toward one of your best styles in the outlook": "Hợp với một trong những lối chơi tốt nhất của bạn", "Belongs to this style": "Thuộc lối chơi này",
  // outlook
  "Style outlook": "Triển vọng lối chơi", "your board + the 2 best jokers of each style": "joker của bạn + 2 joker tốt nhất của mỗi lối", "estimate": "ước lượng",
  "Pairs & sets": "Đôi & bộ", "Held cards": "Bài giữ trên tay", "Face cards": "Bài hình", "Small hands": "Đánh ít lá", "Card ranks": "Theo số bài", "Straights": "Sảnh", "Flushes": "Thùng", "Suits": "Chất bài",
  "Sold to make room": "Bán để lấy chỗ", "show fewer": "thu gọn", "hover a joker for its shop odds": "rê chuột vào joker để xem khả năng gặp trong cửa hàng",
  // best play
  "Best play now": "Nước đi tốt nhất", "Best play": "Nước đi tốt nhất", "each move for this hand simulated through the rest of the round, until the best is clear": "mỗi nước đi được mô phỏng tới hết vòng cho tới khi rõ nước tốt nhất", "heuristic play after it": "các lượt sau chơi theo quy tắc gần đúng",
  "How the game sorts by suit (and breaks rank ties)": "Cách game xếp theo chất (và phân định khi cùng số)", "suit order ♠ ♥ ♣ ♦": "thứ tự chất ♠ ♥ ♣ ♦",
  "discard": "bỏ bài", "to win with this move": "thắng nếu đi nước này", "≈ as good": "≈ ngang bằng",
  "As good as the best move, as far as the simulation can tell": "Mô phỏng không phân biệt được với nước tốt nhất", "Other moves the simulation can't tell apart from this one": "Các nước khác mà mô phỏng không phân biệt được với nước này",
  "These don't score: sent along to draw new cards (a free discard)": "Các lá này không ghi điểm: đánh kèm để rút lá mới (như bỏ bài miễn phí)",
  "In the simulated rounds after this discard, the hand most often played next": "Tay bài hay được đánh nhất sau lần bỏ này trong các vòng mô phỏng",
  "Arrange your hand, left to right:": "Xếp bài từ trái sang phải:", "(play these)": "(đánh các lá này)", "Before playing, set jokers:": "Trước khi đánh, xếp joker:",
  "The game plays the selected cards in the order they sit in your hand, and scores the cards kept left to right; this order scores more than the hand as it sits (counted in the score and win chance)": "Game tính điểm các lá từ trái sang phải theo vị trí trên tay; thứ tự này cao điểm hơn cách xếp hiện tại (đã tính vào điểm và khả năng thắng)",
  "The game scores your jokers left to right as they sit, and you can move them for free before playing. This order scores this play more than your row as it sits (counted in the score and win chance): a Blueprint or Brainstorm next to what it should copy for this hand, or your jokers as you'd arrange them. For this hand only: the order under your jokers is the one for between hands": "Game tính joker từ trái sang phải và bạn được đổi chỗ miễn phí trước khi đánh. Thứ tự này cao điểm hơn cho riêng lượt này; giữa các lượt hãy theo thứ tự ở mục joker",
  "other moves for this hand": "các nước đi khác cho lượt này", ", then": ", rồi", ", then usually": ", rồi thường", "→ then usually": "→ sau đó thường ra", "becomes": "thành", "on": "lên",
  "Your chance to beat this blind if you make this move now, from simulated rounds.": "Khả năng qua Thử Thách này nếu đi nước này, tính từ các vòng mô phỏng.",
  "Verdant Leaf debuffs every card until you sell a joker: this move's cards, score and win chance are after the sale": "Boss làm mọi lá suy yếu tới khi bạn bán một joker: nước đi này tính sau khi bán",
  // options
  "As if bought": "Giả sử đã mua", "the whole page is the advice with these already bought": "toàn bộ trang đang tính như thể bạn đã mua các món này", "back to the real state": "quay lại thực tế", "Remove from the plan": "Gỡ khỏi kế hoạch",
  "Order tips": "Mẹo thứ tự", "doing one thing before another": "nên làm việc nào trước",
  "Cost": "Giá", "Left": "Còn lại", "interest": "lợi tức", "Win chance": "Khả năng thắng", "Board strength": "Sức mạnh", "by Ante 8": "tới Ante 8",
  "Money you'd have left, and the interest it earns per round": "Số tiền còn lại và lợi tức nó sinh ra mỗi vòng",
  "best overall first": "tốt nhất xếp trên", "≈ as good as the row above": "≈ là ngang dòng trên", "best so far": "tốt nhất tới lúc này", "still checking": "đang tính tiếp",
  "still working out": "đang tính", "waits until the rest is ranked": "chờ xếp hạng xong các món khác",
  "Leaving the shop can't be undone, and until the reroll and packs are ranked it can look better than it is": "Rời cửa hàng thì không quay lại được; khi chưa xếp hạng xong đổi mới và các gói, lựa chọn này dễ trông tốt hơn thực tế",
  "Then in the shop": "Sau đó, ở cửa hàng", "after you close the pack": "sau khi đóng gói",
  "can't afford": "không đủ tiền", "You can't afford this right now": "Hiện bạn không đủ tiền mua",
  "As if bought: show all the advice with this bought (about 7s)": "Giả sử đã mua: tính lại toàn bộ lời khuyên như thể đã mua món này",
  "Within simulation noise": "Nằm trong sai số mô phỏng", "Quicker, rougher estimate": "Ước lượng nhanh, kém chính xác hơn",
  "next round": "sang vòng kế tiếp", "reroll": "đổi mới cửa hàng", "skip the pack": "bỏ qua gói", "take nothing": "không lấy gì", "not valued": "chưa định giá được",
  // digging
  "Worth finding in the shop": "Đáng tìm trong cửa hàng", "Jokers": "Joker", "Tarots": "Tarot", "Tarot": "Tarot", "Joker": "Joker", "Action": "Cần làm", "Hand": "Tay bài",
  "add (leftmost)": "thêm (ngoài cùng bên trái)", "add": "thêm",
  "Last blind of the run: no shop after it": "Thử Thách cuối của ván: không còn cửa hàng nào sau đó",
  "score now → with it": "điểm hiện tại → nếu có nó", "still in the shop pool": "còn có thể xuất hiện trong cửa hàng", "★ no Gold sticker": "★ chưa có sticker Vàng", "★ no Gold sticker (this run can earn it)": "★ chưa có sticker Vàng (ván này lấy được)",
  "I need": "Tôi cần", "at": "đạt", "of its score": "điểm mục tiêu", "jokers get you there": "joker giúp bạn đạt mức đó",
  "rows marked ~ use a quicker, rougher estimate": "dòng có dấu ~ là ước lượng nhanh, kém chính xác hơn",
  "A reroll redraws only the card slots, not packs or vouchers": "Đổi mới chỉ thay các ô thẻ, không thay gói hay voucher",
  "Change in the best hand you can make from a fresh deal": "Thay đổi điểm của tay bài tốt nhất từ một lần chia mới", "Chance a given shop shows it, before rerolls": "Khả năng một cửa hàng có nó, chưa tính đổi mới",
  "What it does here": "Tác dụng trong ván này", "every tarot, used the way you sensibly would": "mọi lá tarot, dùng theo cách hợp lý nhất",
  "Card-changing tarots only work on cards in your hand (during a blind or in an opened pack), so these assume you hold suitable ones.": "Tarot đổi bài chỉ dùng được lên bài trên tay (khi đang đánh hoặc lúc mở gói), nên phần này giả định bạn đang cầm lá phù hợp.",
  "Coming with the full analysis (the shop pool, every tarot and the style outlook), shown when it finishes.": "Đang phân tích đầy đủ (joker trong cửa hàng, mọi lá tarot và triển vọng lối chơi); kết quả hiện khi tính xong.",
  "Coming with the full analysis (the shop pool, every tarot and the style outlook), shown when it finishes. Best play seldom changes then, and only between moves about equal.": "Đang phân tích đầy đủ (joker trong cửa hàng, mọi lá tarot và triển vọng lối chơi); kết quả hiện khi tính xong. Nước đi tốt nhất hiếm khi đổi, và chỉ đổi giữa các nước ngang nhau.",
  // gold, footer, empty
  "Gold Stake stickers": "Sticker Stake Vàng", "Heuristic play/discard policy": "Mô phỏng theo quy tắc đánh/bỏ gần đúng",
  "Start or continue a run and this updates by itself.": "Hãy bắt đầu hoặc chơi tiếp một ván, trang sẽ tự cập nhật.",
 
  // bosses whose own text in the game has a number to fill in
  "Playing your most played hand sets money to $0": "Đánh tay bài bạn hay đánh nhất sẽ đặt tiền về $0", "1 in 7 cards drawn face down": "1 trên 7 lá bài được rút sẽ bị úp mặt",
  "−1 hand size": "−1 bài trên tay", "+1 hand size": "+1 bài trên tay",
  "Extra large blind (4× base)": "Thử Thách rất lớn (gấp 4 lần cơ bản)", "Very large blind (6× base)": "Thử Thách cực lớn (gấp 6 lần cơ bản)", "Only 1 hand (blind is 1× base)": "Chỉ được đánh 1 lượt (mục tiêu bằng cơ bản)",
  "Discards 2 random held cards after every hand played": "Bỏ 2 lá ngẫu nhiên trên tay sau mỗi lượt đánh", "First hand is drawn face down": "Tay bài đầu tiên bị úp mặt", "Lowers the level of the hand you play by 1": "Giảm 1 cấp của tay bài bạn đánh",
  "All Clubs are debuffed": "Mọi lá Chuồn bị suy yếu", "All Spades are debuffed": "Mọi lá Bích bị suy yếu", "All Diamonds are debuffed": "Mọi lá Rô bị suy yếu", "All Hearts are debuffed": "Mọi lá Cơ bị suy yếu", "All face cards are debuffed": "Mọi lá bài hình bị suy yếu",
  "Cards drawn face down after each hand": "Bài rút sau mỗi lượt đánh bị úp mặt", "Must play exactly 5 cards": "Phải đánh đúng 5 lá", "Start with 0 discards": "Bắt đầu với 0 lượt bỏ", "No repeat hand types this round": "Không được lặp lại loại tay bài trong vòng này",
  "Only one hand type can be played this round": "Chỉ được đánh một loại tay bài trong vòng này", "After a play or discard, always draw exactly 3 cards": "Sau khi đánh hoặc bỏ, luôn rút đúng 3 lá", "Cards played earlier this ante are debuffed": "Các lá đã đánh trong ante này bị suy yếu",
  "Lose $1 per card played": "Mất $1 cho mỗi lá đánh ra", "Base chips and mult are halved": "Chip và Điểm Nhân cơ bản giảm một nửa", "All face cards are drawn face down": "Mọi lá bài hình bị úp mặt", "Flips and shuffles all jokers": "Lật úp và xáo trộn mọi joker",
  "All cards debuffed until 1 joker is sold": "Mọi lá bị suy yếu tới khi bán 1 joker", "One random joker disabled every hand": "Mỗi lượt đánh, một joker ngẫu nhiên bị vô hiệu", "Forces 1 card to always be selected": "Luôn có 1 lá bị buộc phải chọn",
  // what a joker's worth rests on
  "Survival: saves a lost round once if you scored at least 25% of the blind, then destroys itself (counted in win chances, not in scores)": "Cứu thua: cứu một vòng thua nếu đạt ít nhất 25% mục tiêu rồi tự huỷ (tính vào khả năng thắng, không tính vào điểm)",
  "Changes hand size / hands / discards: simulated": "Đổi số bài trên tay / lượt đánh / lượt bỏ: đã mô phỏng",
  "Economy: $1 more interest per $5 held at each round's end": "Kinh tế: thêm $1 lợi tức cho mỗi $5 đang giữ cuối vòng", "Economy: its sell value grows each round, counted as income": "Kinh tế: giá bán tăng mỗi vòng, tính như thu nhập",
  "Economy: grows every card's sell value (not modelled)": "Kinh tế: tăng giá bán của mọi thẻ (chưa mô phỏng)", "Economy: lets you go to -$20": "Kinh tế: cho phép nợ tới -$20", "Utility: 1 free reroll per shop": "Tiện ích: 1 lần đổi mới miễn phí mỗi cửa hàng",
  "Utility: duplicate jokers can appear": "Tiện ích: joker trùng có thể xuất hiện", "Doubles every probability: simulated": "Nhân đôi mọi xác suất: đã mô phỏng", "Utility: makes cards/jokers, value not simulated": "Tiện ích: tạo thẻ/joker, chưa mô phỏng giá trị",
  "Utility: disables each boss as its blind is set: simulated": "Tiện ích: vô hiệu hoá mọi boss: đã mô phỏng", "Utility: disables the boss when sold (not simulated)": "Tiện ích: bán đi để vô hiệu hoá boss (chưa mô phỏng)",
  "Deck-fixing: changes your cards over time (only this hand's effect is simulated)": "Chỉnh bộ bài: thay đổi bài dần dần (chỉ mô phỏng tác dụng ở lượt này)",
  "Levels the hand of each round's first discard: simulated in this round's play; levels over the run not projected": "Tăng cấp tay bài bị bỏ đầu tiên mỗi vòng: đã mô phỏng cho vòng này, chưa dự phóng cả ván",
  // vouchers
  "+1 hand every round": "+1 lượt đánh mỗi vòng", "+1 discard every round": "+1 lượt bỏ mỗi vòng", "+1 joker slot: add jokers instead of selling one": "+1 ô joker: thêm joker mà không phải bán bớt",
  "rerolls cost $2 less": "đổi mới rẻ hơn $2", "everything in the shop 25% off": "mọi thứ trong cửa hàng giảm 25%", "everything in the shop 50% off": "mọi thứ trong cửa hàng giảm 50%",
  "−1 ante, but −1 hand every round": "−1 ante, nhưng −1 lượt đánh mỗi vòng", "−1 ante, but −1 discard every round": "−1 ante, nhưng −1 lượt bỏ mỗi vòng", "+1 consumable slot": "+1 ô vật phẩm tiêu hao",
  "more tarots in the shop, so fewer jokers per slot": "cửa hàng có nhiều tarot hơn nên ít joker hơn", "more planets in the shop, so fewer jokers per slot": "cửa hàng có nhiều lá thiên thể hơn nên ít joker hơn",
  "planets you hold give ×1.5 mult for their hand": "lá thiên thể đang giữ cho ×1.5 Điểm Nhân với tay bài của nó", "Celestial packs always contain your most played hand's planet": "gói Thiên Thể luôn có lá của tay bài bạn đánh nhiều nhất",
  "one boss reroll an ante, $10": "mỗi ante đổi boss một lần, $10", "boss rerolls, $10 each": "đổi boss, $10 mỗi lần",
  // consumables
  "creates a random Legendary joker": "tạo một joker Huyền Thoại ngẫu nhiên", "+1 level to every poker hand": "+1 cấp cho mọi tay bài", "creates 2 random planets": "tạo 2 lá thiên thể ngẫu nhiên", "creates 2 random tarots": "tạo 2 lá tarot ngẫu nhiên", "creates a random joker": "tạo một joker ngẫu nhiên",
  "copies the last tarot or planet used": "sao chép lá tarot hoặc thiên thể vừa dùng gần nhất", "+$20, destroys 5 random cards in your hand": "+$20, huỷ 5 lá ngẫu nhiên trên tay",
  "copies a random joker, destroys the others (eternal ones stay); averaged over which one": "sao chép một joker ngẫu nhiên, huỷ các joker còn lại (trừ joker vĩnh hằng); lấy trung bình",
  "Polychrome on a random joker without an edition, destroys the others (eternal ones stay); averaged": "Đa Sắc cho một joker ngẫu nhiên chưa có hiệu ứng, huỷ các joker còn lại (trừ joker vĩnh hằng); lấy trung bình",
  "Negative on a random joker, −1 hand size (not valued)": "Âm Bản cho một joker ngẫu nhiên, −1 bài trên tay (chưa định giá)", "no joker without an edition to hit": "không có joker nào chưa có hiệu ứng",
  "no target in your hand makes your run worth more now": "không lá nào trên tay đáng dùng lúc này", "use it before the blind": "dùng trước khi vào Thử Thách", "added to your deck": "thêm vào bộ bài",
}));

const ENHANCED = { Mult: "Bội Suất", Bonus: "Nâng Cấp", Wild: "Tự Do", Steel: "Thép", Glass: "Thuỷ Tinh", Gold: "Hoàng Kim", Stone: "Đá", Lucky: "May Mắn" };
// What a tarot does to its cards ("Gold" alone is a stake elsewhere)
const onCards = (s, t) => ENHANCED[s] ? `thành lá ${ENHANCED[s]}` : t(s);

// What a playing card has on it: "Q♣ [lucky] (foil) <Red seal> +5 perma DEBUFFED"
const ON_CARD = { ...Object.fromEntries(Object.entries(ENHANCED).map(([k, v]) => [`[${k.toLowerCase()}]`, v])), "(foil)": "Ánh Kim", "(holo)": "Lấp Lánh", "(polychrome)": "Đa Sắc", "(negative)": "Âm Bản", "<Red seal>": "Ấn Đỏ", "<Blue seal>": "Ấn Xanh", "<Gold seal>": "Ấn Hoàng Kim", "<Purple seal>": "Ấn Tím", DEBUFFED: "bị vô hiệu" };
const cardWith = (m) => `${m[1]} (${m[2].match(/\[\w+\]|\(\w+\)|<\w+ seal>|\+[\d.]+ perma|DEBUFFED/g).map((p) => ON_CARD[p] || p.replace(" perma", " Chip")).join(", ")})`;

// Tokens: {N} a name, {n} a number with its signs, {*} anything (short), {**} anything at all.
// The groups are $1, $2…; `=1` translates group 1 on its own first.
const RULES = [
  ["((?:10|[2-9JQKA])[♠♥♣♦])((?: \\[\\w+\\]| \\(\\w+\\)| <\\w+ seal>| \\+[\\d.]+ perma| DEBUFFED)+)", cardWith],
  // header, status
  ["analysing… step {n} of {n}, (\\d+) (s|min)(?: \\(a newer state from the game stops it\\))?", (m) => `đang phân tích… bước ${m[1]}/${m[2]}, ${m[3]} ${m[4] === "s" ? "giây" : "phút"}`],
  ["best so far at {n} s, or", "trả lời tạm sau $1 giây, hoặc"], ["over the {n} s limit, finishing a step", "quá hạn $1 giây, đang làm nốt một bước"],
  ["game not running \\(last seen {n} (s|min) ago\\)", (m) => `game không chạy (thấy lần cuối ${m[1]} ${m[2] === "s" ? "giây" : "phút"} trước)`],
  ["No run in progress \\({**}\\)\\.", "Chưa có ván nào đang chơi."], ["Couldn't analyse this moment: {**}\\.", "Không phân tích được lúc này: $1."],
  // rounds
  ["{n} chips", "$1 điểm"], ["reward (\\$\\d+|none) \\+ \\$(\\d+)/hand left \\+ interest", (m) => `thưởng ${m[1] === "none" ? "$0" : m[1]} + $${m[2]}/lượt đánh còn dư + lợi tức`],
  ["\\(with Mr\\. Bones' save: {n}\\)", "(tính cả Mr. Bones: $1)"],
  ["Next ante with these jokers: you score", "Ante sau với dàn joker này: bạn đạt"], ["of what Ante (\\d+)'s boss needs \\({n}\\)", "điểm mà boss Ante $1 đòi hỏi ($2)"],
  ["Your current jokers against next ante's boss, {**}, each as likely: .*", "Dàn joker hiện tại đấu với boss của ante sau (mọi boss có thể gặp, khả năng như nhau): điểm trung bình đạt được so với mục tiêu của một boss thường, chưa tính joker mới."],
  ["not simulated, of the (\\d+) bosses it can be: {**}", "Có vài hiệu ứng trong $1 boss có thể gặp chưa được mô phỏng: =2"], ["not simulated: {**}", "Chưa mô phỏng: =1"],
  ["any of the (\\d+) it can be", "một trong $1 boss có thể gặp"], ["the one it can be", "boss duy nhất có thể gặp"],
  ["chance of a joker that gets {*} to {n}", "khả năng có joker giúp đạt $2 ở =1"], ["its chance of a joker that gets {*} to {n} comes with the full analysis", "khả năng có joker giúp đạt $2 ở =1 sẽ có khi phân tích xong"],
  ["doubles your money \\(max \\+\\$40\\): \\+\\$(\\d+) now", "nhân đôi tiền (tối đa +§40): +$$1 ngay"], ["\\+(\\d+) levels(?: in all)? to the hand named on the tag", "+$1 cấp cho tay bài ghi trên nhãn"], ["\\+(\\d+) levels(?: in all)? to {N}", "+$1 cấp cho $2"],
  ["with your (\\d+) Double Tags?", "nhờ $1 Nhãn Nhân Đôi"], ["Your (\\d+) Double Tags? .*", "Các Nhãn Nhân Đôi của bạn sao chép nhãn kế tiếp, nên bỏ qua lúc này nhận nhãn nhiều lần"],
  ["keep your \\$(-?\\d+)", "giữ $$1"], ["keep {*}", "giữ =1"], ["reroll {*}", "đổi =1"],
  ["(Play|Skip): {n} through this ante, {n} against the next ante's boss, ×([\\d.]+) strength by Ante 8\\.", (m) => `${m[1] === "Play" ? "Chơi" : "Bỏ qua"}: ${m[2]} qua ante này, ${m[3]} thắng boss ante sau, sức mạnh tới Ante 8 ×${m[4]}.`],
  ["Skip counts only what skipping costs\\.", "Phía bỏ qua chỉ tính cái giá phải trả."],
  ["Worked out with your \\$(-?\\d+) now, before you spend any of it\\.", "Tính với $$1 hiện có, trước khi bạn tiêu."],
  ["Chance to get through this ante \\(playing: .*", "Hai phía được so bằng: khả năng qua ante này × khả năng thắng boss ante sau × sức mạnh tới Ante 8. Bỏ qua thì mất một cửa hàng nhưng được nhãn. “Ngang nhau” nghĩa là chênh lệch nằm trong sai số. Đây là ước lượng."],
  ["Keep: {n} against {*}\\. Reroll: {n} on average against the (\\d+) it can become\\.", "Giữ: $1 thắng =2. Đổi: trung bình $3 với $4 boss có thể thay vào."],
  ["Next ante's boss {n} → {n}\\.", "Boss ante sau $1 → $2."], ["\\$10 less: strength by Ante 8 ×([\\d.]+)\\.", "Mất §10: sức mạnh tới Ante 8 ×$1."],
  ["Director's Cut or Retcon: .*|{N} or {N}: Reroll Boss for .*", "So khả năng thắng boss này với trung bình các boss có thể thay vào, đã tính §10 phải trả. Đây là ước lượng."],
  // jokers
  ["Your jokers (\\d+/\\d+)", "Joker của bạn $1"], ["without it: {**}", "nếu thiếu: =1"], ["perishable (\\d+)", "dễ hỏng: $1 vòng"], ["avg {n}", "TB $1"],
  ["From simulated {*} rounds; junk hands played to dig are left out", "Từ các vòng mô phỏng (=1), không tính tay bài đánh chỉ để rút lá mới"],
  ["if {*} (?:isn't|aren't) moved each hand", "nếu không dời =1 mỗi lượt"],
  ["Projection under a simple assumption; an estimate\\.(?: Score against {*}'s boss with it: {n} now, {n} then\\.)?", (m) => `Dự phóng theo giả định đơn giản, chỉ là ước lượng.${m[1] ? ` Điểm so với boss ${m[1]} khi có nó: ${m[2]} hiện tại, ${m[3]} về sau.` : ""}`],
  ["then scores", "khi đó đạt"], ["of {*}'s boss", "mục tiêu boss $1"], ["{n} of your points", "$1 số điểm của bạn"], ["{n} of shops show it", "$1 cửa hàng có nó"], ["\\(sell {**}\\)", "(bán $1)"], ["all (\\d+) styles", "cả $1 lối chơi"], ["show all (\\d+)", "xem cả $1"],
  ["score against the {*} boss \\({n}\\)", "điểm so với boss $1 ($2)"],
  // growth: "↗ +3 Chips after 3 rounds (as the simulated player plays them on your board, mean of 16 runs)"
  ["([↗↘]) {**}", (m, t) => `${m[1]} ${t(m[2])}`],
  ["{**} after (\\d+) rounds \\(as the simulated player plays them on your board, mean of \\d+ runs\\)", "=1 sau $2 vòng"],
  ["no change", "không đổi"], ["{n} Mult", "$1 Điểm Nhân"], ["{n} Chips", "$1 Chip"], ["used up", "dùng hết"],
  ["\\+×([\\d.]+) after 1 ante, if you use 2 planets", "+×$1 sau 1 ante, nếu dùng 2 lá thiên thể"], ["\\+×([\\d.]+) after 1 ante, if 1 card is added to your deck", "+×$1 sau 1 ante, nếu thêm 1 lá vào bộ bài"],
  ["\\+×([\\d.]+) after 1 ante \\(2 small/big blinds\\), but destroys a joker each time", "+×$1 sau 1 ante (2 lần Cược Nhỏ/Lớn), nhưng mỗi lần huỷ một joker"], ["\\+×([\\d.]+) if you sell 2 cards before the boss \\(resets after it\\)", "+×$1 nếu bán 2 thẻ trước boss (hạ boss là về 0)"],
  ["fades: {n} Mult after 1 ante \\({n} per round\\)", "giảm dần: còn $1 Điểm Nhân sau 1 ante ($2 mỗi vòng)"], ["\\+{n} Mult for each booster pack skipped instead of opened(?: \\(.*\\))?", "+$1 Điểm Nhân mỗi gói bỏ qua thay vì mở"],
  ["\\+{n} Mult after 1 ante for the reroll you'd do anyway, \\+{n} for each more(?: \\(.*\\))?", "+$1 Điểm Nhân sau 1 ante từ lần đổi mới đằng nào cũng làm, +$2 cho mỗi lần thêm"],
  ["{*}: not modelled, valued at its size now", "=1: chưa mô phỏng, tính theo mức hiện tại"],
  ["grows by destroying the joker to its right at each blind", "tăng khi huỷ joker bên phải ở mỗi Thử Thách"], ["grows from each Glass card that breaks", "tăng mỗi khi một lá thuỷ tinh vỡ"], ["adds Chips for good to each card it scores", "cộng Chip vĩnh viễn cho mỗi lá ghi điểm"],
  ["grows from each face card destroyed", "tăng mỗi khi một lá bài hình bị huỷ"], ["grows from each Tarot used", "tăng mỗi lá Tarot đã dùng"], ["grows each time a hand type is played again", "tăng mỗi lần đánh lại cùng loại tay bài"],
  ["Economy: money at the end of a round won, .*", "Kinh tế: tiền cuối mỗi vòng thắng, đo trên các Thử Thách của ante này và tính như thu nhập"],
  ["Deck-fixing: each round a copy of the card .*", "Chỉnh bộ bài: mỗi vòng thêm một bản sao của lá đáng giá nhất ở lượt đầu (đánh một lá duy nhất); đã dự phóng tới Ante 8"],
  ["Deck-fixing: a Stone card into your deck .*", "Chỉnh bộ bài: thêm một lá đá vào bộ bài ở mỗi Thử Thách; mô phỏng cho các vòng sắp tới, chưa dự phóng cả ván"],
  ["Utility: 2 Common jokers as each blind is set .*", "Tiện ích: 2 joker Thường ở mỗi Thử Thách khi còn ô trống; mô phỏng cho các vòng sắp tới, chưa dự phóng cả ván"],
  // best play
  ["(\\d+) cards? only to redraw", "$1 lá chỉ để rút lá mới"], ["~{n} \\({n} of rounds\\)", "~$1 ($2 số vòng)"], ["(\\d+) other moves? just as good \\(below\\)", "$1 nước khác tốt ngang (xem dưới)"],
  ["[Uu]se {*}", "dùng =1"], ["([Ss])ell {*}", (m, t) => `${m[1] === "S" ? "Bán" : "bán"} ${t(m[2])}`],
  ["discard", "bỏ bài"], ["⏱ Best so far", "⏱ Tốt nhất tới lúc này"], ["⏱ Some choices: best so far", "⏱ Vài lựa chọn: tốt nhất tới lúc này"],
  ["Better for {*}, still in your draw pile:", "Hợp với $1 hơn, còn trong chồng rút:"],
  ["\\(([+−-]?[\\d.]+%) win\\)", "($1 thắng)"],
  ["Best play (?:stopped|.*) after (\\d+) rounds.*", "Dừng ở giới hạn thời gian sau $1 vòng mô phỏng, đây là nước tốt nhất tới lúc đó. Phân tích đầy đủ vẫn chạy tiếp và sẽ thay kết quả này."],
  ["Your chance to beat this blind if you make this move now, from simulated rounds\\. The ranking also counts .*", "Khả năng qua Thử Thách này nếu đi nước này, tính từ các vòng mô phỏng. Xếp hạng còn tính cả phần vòng này để lại cho joker, bộ bài và thiên thể."],
  [".*Difference from the best move: win chance.*", "Chênh lệch so với nước tốt nhất: khả năng thắng, lá thiên thể nhận được, tiền, và phần để lại cho joker tăng dần và bộ bài"],
  ["Select both: the left card becomes a copy of the right one, so put {*} to the right of {*} first", "Chọn cả hai: lá trái thành bản sao của lá phải, nên đặt $1 bên phải $2 trước"],
  ["Not used in this look-ahead \\(no modelled effect on this hand\\): {**}", "Chưa tính trong phần này (không có tác dụng được mô phỏng lên lượt này): $1"], ["Keep for a later hand: {**}", "Để dành cho lượt sau: $1"],
  ["face-down card, (.*)", "lá úp, $1"],
  // options
  ["Your options vs {*}", "Lựa chọn của bạn (đấu =1)"], ["Pick from the pack vs {*}", "Chọn từ gói (đấu =1)"],
  ["(?:A first ranking: .*?)?Everything you can buy now, ranked by win chance × strength by Ante 8 \\(win chance now {n}\\).*", "Mọi thứ mua được lúc này, xếp theo khả năng thắng × sức mạnh tới Ante 8 (hiện tại $1), có tính boss ante sau. ≈: quá sát dòng trên để phân biệt. Gói và đổi mới là trung bình những gì có thể ra. Đây là ước lượng."],
  ["(?:A first ranking: .*?)?Ranked by win chance × strength by Ante 8 \\(win chance now {n}\\) after each pick.*", "Xếp theo khả năng thắng × sức mạnh tới Ante 8 sau mỗi lựa chọn (hiện tại $1). Đây là ước lượng."],
  ["Tied with the row above: too close to tell which is better\\. In a tie.*", "Ngang dòng trên: quá sát để biết cái nào hơn. Khi ngang nhau, “sang vòng kế tiếp” xếp trước vì giữ được tiền."], ["Tied with the row above: .*", "Ngang dòng trên: quá sát để biết cái nào hơn."],
  ["Money left after this, and the interest it earns .*", "Tiền còn lại sau lựa chọn này và lợi tức cuối vòng: §1 cho mỗi §5 (tối đa tính tới §25, nhiều hơn khi có voucher). Trong ngoặc là thay đổi so với lợi tức hiện tại; chưa tính tiền thưởng của Thử Thách"],
  ["int (\\$\\d+)(.*)", "lãi $1$2"],
  ["pick {**}", "chọn =1"], ["replace {**}", "thay =1"], ["{*}, put it rightmost", "=1, đặt ngoài cùng bên phải"], ["{*} \\(place (\\d+)\\)", "=1 (vị trí $2)"], ["{N} \\+ {N}", "$1 + $2"],
  ["hold it", "giữ lại"], ["use it during a blind", "dùng khi đang đánh"], ["{*} \\(you have it\\)", "=1 (bạn đang có)"],
  ["scores {n} of {*}'s boss \\(now {n}\\)(; the next ante's boss too, .*)?", "đạt $1 mục tiêu boss $2 (hiện tại $3)"], ["no slot \\(.*\\)", "không còn ô (không bán được joker nào để lấy chỗ)"],
  ["(\\d+) jokers{*}?", "$1 joker"], ["sells for \\$(\\d+)", "bán được $$1"], ["no more rent \\(\\$3 a round\\)", "hết phải trả tiền thuê (§3 mỗi vòng)"],
  ["(\\d+) tarots, best is usually {N}(.*)", "$1 lá tarot, tốt nhất thường là $2=3"], ["(\\d+) planets, best is usually {N} \\({n} of packs\\)(.*)", "$1 lá thiên thể, tốt nhất thường là $2 ($3 số gói)=4"], ["(\\d+) spectral cards, best is usually {N}(.*)", "$1 lá quang phổ, tốt nhất thường là $2=3"],
  ["pick (\\d+) of (\\d+) playing cards.*", "chọn $1 trong $2 lá bài"], ["\\(you pick 2; counted as your best 1\\)", "(được chọn 2, tính theo lá tốt nhất)"],
  ["(\\d+) new cards; buy the best joker if it helps and fits the \\$(\\d+) left", "$1 thẻ mới; mua joker tốt nhất nếu có ích và vừa $$2 còn lại"], ["(\\d+) new cards; .*", "$1 thẻ mới"],
  ["1st {*}(, sell {*} for it)?", (m, t) => `trước tiên ${t(m[1])}${m[3] ? `, bán ${t(m[3])} để lấy chỗ` : ""}`], ["2nd {*}, sell {*} for it", "sau đó =1, bán =2 để lấy chỗ"], ["2nd {*}", "sau đó =1"], ["sell {*} for it", "bán =1 để lấy chỗ"],
  ["selling {*} instead is as good, as far as the simulated rounds can tell", "bán =1 thay vào cũng tốt ngang"], ["heuristic: valued as one move", "ước lượng, tính gộp như một nước"],
  ["★ {*} has no Gold sticker yet: selling it gives that up this run", "★ $1 chưa có sticker Vàng: bán đi là bỏ cơ hội trong ván này"], ["levels up {*}", "tăng cấp $1"],
  ["interest cap \\$(\\d+) → \\$(\\d+) per round", "trần lợi tức $$1 → $$2 mỗi vòng"], ["\\+1 shop card slot \\((\\d+) → (\\d+) per shop and reroll\\)", "+1 ô thẻ trong cửa hàng ($1 → $2)"],
  ["perishable: (\\d+) rounds", "dễ hỏng: $1 vòng"], ["rental \\$3/round", "tiền thuê §3/vòng"], ["eternal: can't sell", "vĩnh hằng: không bán được"], ["worth about \\$(\\d+) an ante \\(estimate\\)", "đáng giá khoảng $$1 mỗi ante (ước lượng)"], ["hold (\\d+)", "giữ $1"],
  ["about {n} more planets by Ante 8 \\(estimate\\)", "thêm khoảng $1 lá thiên thể tới Ante 8 (ước lượng)"],
  ["needs a free joker slot, .*", "cần một ô joker trống"], ["needs (\\d+) cards? in hand", "cần $1 lá trên tay"],
  // tips
  ["{N} stays in the shop all ante: you can buy it in the last shop before the boss and keep the \\$(\\d+) for this shop's other buys or rerolls", "$1 nằm trong cửa hàng suốt ante: có thể để tới cửa hàng cuối trước boss hãy mua, giữ $$2 cho món khác hoặc đổi mới lúc này"],
  ["then sell it back: \\+\\$(\\d+)", "rồi bán lại ngay: +$$1"],
  ["Buy {N} \\(\\$(\\d+)\\) before using {N}, then sell it back: \\+\\$(\\d+)", "Mua $1 ($$2) trước khi dùng $3 rồi bán lại: +$$4"], ["Use {N} before {N}: \\+\\$(\\d+) more from {N}", "Dùng $1 trước $2: thêm $$3 từ $4"],
  ["Use {N} before {N}, so .*", "Dùng $1 trước $2 để $2 tạo thêm một lá $1"], ["Buy {N} before opening packs or rerolling: .*", "Mua $1 trước khi mở gói hay đổi mới để được tăng khả năng ra hiệu ứng"],
  ["Before {N}: it .*", "Trước khi dùng $1: nó chọn ngẫu nhiên một joker và huỷ các joker còn lại, nên bán trước những joker bạn không muốn nó chọn"], ["Use {N} before {N}: an edition .*", "Dùng $1 trước $2: hiệu ứng nhận được sẽ có trên bản sao"],
  // dig
  ["(score|win chance) now → with it", (m) => `${m[1] === "score" ? "điểm" : "khả năng thắng"} hiện tại → nếu có nó`],
  ["chance to see one: ?{**}", "khả năng gặp: =1"], ["chance to see one:", "khả năng gặp:"], ["chance to see one in the shop after this blind:", "khả năng gặp ở cửa hàng sau Thử Thách này:"], ["\\+?(\\d+) rerolls?( \\(\\$\\d+\\))?", "đổi mới $1 lần$2"], ["\\(each redraws (\\d+) cards\\)", "(mỗi lần ra $1 thẻ mới)"],
  ["Score vs {*}", "Điểm / =1"], ["Your average score as a share of what {*}'s boss needs \\(its target alone\\): not a win chance", "Điểm trung bình của bạn so với mục tiêu của boss $1: không phải khả năng thắng"],
  ["Share of the {*} boss target you reach on average: now {n}, with it {n}", "Tỉ lệ trung bình đạt được so với mục tiêu boss $1: hiện tại $2, có nó $3"], ["now {n}, with it {n}", "hiện tại $1, có nó $2"],
  ["ranked by your score against {*}'s boss", "xếp theo điểm so với boss $1"], ["ranked by the chance at {*}", "xếp theo khả năng thắng =1"], ["{*}'s boss", "boss $1"],
  ["Your board projected ([\\d.]+) antes ahead: .*", "Sức mạnh dàn joker của bạn dự phóng $1 ante tới (Ante 8): joker tăng dần được tính lớn lên, tay bài chính được lên cấp bằng thiên thể, tiền được quy ra những gì mua được ở các cửa hàng sau. ×1.00 là bằng hiện tại, cao hơn là mạnh hơn. Đây là ước lượng."],
  // tarots
  ["{*}, on the cards worth most in hands you'd hold", (m, t) => `${onCards(m[1], t)}, dùng lên lá đáng giá nhất trong tay bài thường gặp`], ["{*}: no target worth it in hands you'd hold", (m, t) => `${onCards(m[1], t)}: không có lá nào đáng dùng trong tay bài thường gặp`],
  ["{*}(?: on (.+?))? \\((?:the cards worth most to your run|as good: (.+))\\)", (m, t) => `${onCards(m[1], t)}${m[2] ? ` lên ${m[2]}` : ""}${m[3] ? ` (ngang nhau: ${m[3].replace(/ or /g, " hoặc ")})` : ""}`],
  ["→ {*}", "đổi thành chất $1"], ["\\+1 rank", "+1 số"], ["destroys", "huỷ"], ["2 copies", "2 bản sao"], ["the first becomes a copy of the second", "lá đầu thành bản sao của lá sau"],
  ["{N} \\(not modelled\\)", "$1 (chưa mô phỏng)"],
  ["destroys a random card in hand, adds (\\d+) enhanced (face cards|Aces|numbered cards) \\(random suits and enhancements\\)", (m) => `huỷ một lá ngẫu nhiên trên tay, thêm ${m[1]} ${{ "face cards": "lá bài hình", Aces: "lá Át", "numbered cards": "lá số" }[m[2]]} có cường hoá (chất và cường hoá ngẫu nhiên)`],
  ["every card in your hand becomes one random (suit|rank) \\(averaged over the \\d+\\)(, −1 hand size)?", (m) => `mọi lá trên tay thành cùng một ${m[1] === "suit" ? "chất" : "số"} ngẫu nhiên (lấy trung bình)${m[2] ? ", −1 bài trên tay" : ""}`],
  ["creates a random Rare joker, sets your money to \\$0 \\(−\\$(\\d+)\\)", "tạo một joker Quý ngẫu nhiên, đặt tiền về §0 (mất $$1)"], ["doubles money: \\+\\$(\\d+)", "nhân đôi tiền: +$$1"], ["\\+\\$(\\d+) \\(your jokers' sell value, max \\$50\\)", "+$$1 (giá bán joker của bạn, tối đa §50)"],
  ["the extra \\$(\\d+) adds about {n} points of next-ante reach .*", "$$1 thêm này đáng khoảng $2 điểm % so với boss ante sau"],
  ["{n} chance: one of your (\\d+) jokers without an edition gets {*} 15% / {*} 35% / {*} 50%", "$1 khả năng: một trong $2 joker chưa có hiệu ứng nhận Đa Sắc 15% / Óng Ánh 35% / Tráng Bạc 50%"],
  ["{*} 15% / {*} 35% / {*} 50%", "Đa Sắc 15% / Óng Ánh 35% / Tráng Bạc 50%"],
  ["{N}: its effect isn't valued, only what skipping costs", "$1: chưa định giá được hiệu ứng, chỉ tính cái giá phải trả khi bỏ qua"],
  // plan notes
  ["{*} \\(−\\$(\\d+)\\)", "=1 (−$$2)"], ["{*} \\(−\\$(\\d+), sold {*} \\+\\$(\\d+)\\)", "=1 (−$$2, bán =3 +$$4)"], ["{*} \\(−\\$(\\d+); its effect is not modelled\\)", "=1 (−$$2; chưa mô phỏng hiệu ứng)"], ["{*}: can't afford it \\(\\$(-?\\d+) left\\)", "=1: không đủ tiền (còn $$2)"],
  // gold, footer
  ["(\\d+) missing", "còn thiếu $1"], ["analysed in (\\d+) ms", (m) => `phân tích trong ${(m[1] / 1000).toFixed(1)} giây`], ["save (\\d+|\\?) s old", "bản lưu cách đây $1 giây"],
  // a side's own wording joined by a colon or a semicolon, piece by piece
  ["{*} \\((\\d+)/(\\d+)\\)", "=1 ($2/$3)"],
];

const NAME = "[\\uE000-\\uF8FF]", NUM = "[+−±×$~-]*\\d[\\d.,]*(?:e\\+\\d+)?%?";
let rules = [], names = new Map(), nameRe = null, english = [], back = [];
const done = new Map(); // text → its translation, and each translation → itself

function compile() {
  rules = RULES.map(([p, to]) => {
    const src = p.replace(/\{N\}/g, `(${NAME}|[A-Z0-9][^ ]*(?: [A-Z][^ ]*)*)`).replace(/\{n\}/g, `(${NUM})`).replace(/\{\*\*\}/g, "(.+)").replace(/\{\*\}/g, "(.+?)");
    return [new RegExp(`^(?:${src})$`, "s"), to];
  });
}

// One piece without surrounding space
function piece(s) {
  if (!/[A-Za-z]{2}/.test(s) && !/^\p{Co}/u.test(s)) return s;
  const known = EXACT.get(s) ?? EXACT.get(s.replace(/[\uE000-\uF8FF]/g, (c) => english[c.charCodeAt(0) - 0xE000] ?? c));
  if (known != null) return known;
  for (const [re, to] of rules) {
    const m = re.exec(s);
    if (!m) continue;
    if (typeof to === "function") return to(m, line);
    // `$1` a group, `$$1` a group after a dollar sign, `=1` a group translated, `§` a dollar sign
    return to.replace(/\$\$(\d)|\$(\d)|=(\d)|§/g, (_, money, plain, own) => money ? "$" + (m[money] ?? "") : plain ? m[plain] ?? "" : own ? (m[own] ? line(m[own]) : "") : "$");
  }
  return s;
}

// Whole, else split at the page's own separators
function line(s) {
  const [, before, core, after] = /^(\s*(?:(?:[:;,·]|💡) )?)(.*?)(\s*)$/s.exec(s);
  if (!core) return s;
  const one = piece(core);
  if (one !== core) return before + one + after;
  for (const sep of [/(\s*·\s*)/, /(; )/, /(: )/]) {
    if (!sep.test(core)) continue;
    const parts = core.split(sep), out = parts.map((p, i) => i % 2 ? p : p && line(p));
    if (out.some((o, i) => o !== parts[i])) return before + out.join("") + after;
  }
  return s;
}

function vi(text) {
  if (!/[A-Za-z]{2}/.test(text)) return text;
  const had = done.get(text);
  if (had != null) return had;
  const out = text.split("\n").map((l) => {
    const t = l.trim();
    if (EXACT.has(t)) return l.replace(t, () => EXACT.get(t));
    const coded = nameRe ? l.replace(nameRe, (n) => names.get(n)) : l;
    return line(coded).replace(/[\uE000-\uF8FF]/g, (c) => back[c.charCodeAt(0) - 0xE000] ?? c);
  }).join("\n");
  if (done.size > 20000) done.clear();
  done.set(text, out);
  done.set(out, out);
  return out;
}

function translate(node) {
  if (node.nodeType === Node.TEXT_NODE) {
    if (node.parentNode && /^(SCRIPT|STYLE)$/.test(node.parentNode.nodeName)) return;
    const t = vi(node.data);
    if (t !== node.data) node.data = t;
    return;
  }
  if (node.nodeType !== Node.ELEMENT_NODE) return;
  for (const el of [node, ...node.querySelectorAll("[title]")]) {
    const was = el.getAttribute("title");
    if (was) { const t = vi(was); if (t !== was) el.setAttribute("title", t); }
  }
  const w = document.createTreeWalker(node, NodeFilter.SHOW_TEXT);
  while (w.nextNode()) translate(w.currentNode);
}

const namesReady = (async () => {
  if (document.readyState === "loading") await new Promise((ok) => addEventListener("DOMContentLoaded", ok, { once: true }));
  const button = document.getElementById("lang");
  button.textContent = VI_ON ? "English" : "Tiếng Việt";
  if (!VI_ON) return;
  document.documentElement.lang = "vi";
  try {
    const j = await (await fetch("/api/names", { cache: "no-store" })).json();
    for (const [en, local] of j.bosses) EXACT.set(en, local);
    j.names.forEach(([en, local], i) => { names.set(en, String.fromCharCode(0xE000 + i)); english[i] = en; back[i] = local; });
    // (the rank "10" is a name too: it's the same in every language, and part of card names)
    const all = [...names.keys()].filter((n) => /[A-Za-z]/.test(n)).sort((a, b) => b.length - a.length).map((n) => n.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
    if (all.length) nameRe = new RegExp(`(?<![\\w-])(?:${all.join("|")})(?![\\w-])`, "g");
  } catch (e) {} // the names stay in English
  compile();
  document.title = vi(document.title);
  translate(document.body);
  new MutationObserver((changes) => {
    for (const c of changes) c.type === "attributes" ? translate(c.target) : c.addedNodes.forEach(translate);
  }).observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ["title"] });
})();
