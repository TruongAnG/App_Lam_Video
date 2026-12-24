//! Bảng từ thường gặp và hình đi kèm, soạn tay. Dùng khi dựng video không cần AI và khi tìm hình.
//! Mỗi dòng: hình | từ tiếng Việt | từ tiếng Anh. Dòng không có hình là những cụm không nên gợi hình.

/// Đọc bảng: gọi `f(hình, từ, có phải tiếng Anh)` cho từng từ
pub fn moi_tu(mut f: impl FnMut(&'static str, &'static str, bool)) {
    for d in BANG.lines().map(str::trim).filter(|d| !d.is_empty()) {
        let mut p = d.split('|').map(str::trim);
        let hinh = p.next().unwrap_or("");
        for (cot, anh) in [(p.next(), false), (p.next(), true)] {
            for t in cot.unwrap_or("").split(',').map(str::trim).filter(|t| !t.is_empty()) {
                f(hinh, t, anh);
            }
        }
    }
}

/// Bối cảnh hợp với lời: cụm từ dài khớp trước
pub const NOI: &[(&str, &str)] = &[
    ("bien", "bãi biển, biển, sóng biển, hòn đảo, đảo hoang, thuyền, beach, sea, ocean, island"),
    ("duoi_nuoc", "đáy biển, dưới biển, dưới nước, đại dương, cá mập, cá voi, cá heo, san hô, tàu ngầm, underwater, shark, whale, dolphin, coral"),
    ("rung", "khu rừng, rừng, cây cối, con hổ, con khỉ, forest, jungle, woods"),
    ("nui", "ngọn núi, đỉnh núi, dãy núi, leo núi, núi, mountain, mountains, hill"),
    ("nui_lua", "núi lửa, dung nham, volcano, lava"),
    ("vu_tru", "vũ trụ, trái đất, mặt trăng, mặt trời, hành tinh, ngôi sao, thiên hà, tên lửa, phi hành gia, sao hoả, sao hỏa, lỗ đen, hố đen, vệ tinh, space, planet, planets, moon, galaxy, rocket, astronaut, universe"),
    ("bep", "nhà bếp, bếp, nấu ăn, nấu, cơm, món ăn, bữa ăn, bữa cơm, bữa sáng, bữa tối, tủ lạnh, nồi cơm, kitchen, cook, cooking, dinner, breakfast, fridge"),
    ("phong_ngu", "phòng ngủ, đi ngủ, giấc ngủ, mất ngủ, ngủ, thức dậy, giường, giấc mơ, bedroom, sleep, asleep, bed, dream"),
    ("dem", "ban đêm, nửa đêm, đêm khuya, buổi tối, đêm, night, midnight"),
    ("lop_hoc", "lớp học, trường học, đi học, học sinh, học bài, bài học, giáo viên, thầy giáo, cô giáo, kỳ thi, bài thi, ôn thi, sinh viên, classroom, school, student, students, teacher, exam, study"),
    ("van_phong", "văn phòng, công ty, làm việc, đi làm, công việc, máy tính, sếp, đồng nghiệp, cuộc họp, doanh nghiệp, khởi nghiệp, office, company, work, boss, meeting, computer"),
    ("benh_vien", "bệnh viện, bác sĩ, y tá, bệnh nhân, phẫu thuật, căn bệnh, bị bệnh, hospital, doctor, nurse, patient, surgery"),
    ("trong_nguoi", "bộ não, não, trái tim, nhịp tim, quả tim, mạch máu, máu, cơ thể, phổi, dạ dày, tế bào, vi khuẩn, virus, brain, heart, blood, body, lungs, stomach, cells, bacteria"),
    ("phong_lab", "thí nghiệm, phòng thí nghiệm, nhà khoa học, các nhà khoa học, nghiên cứu, hoá học, hóa học, phát minh, laboratory, scientist, scientists, experiment, research, chemistry"),
    ("duong", "con đường, trên đường, ngoài đường, đường cao tốc, giao thông, kẹt xe, tắc đường, xe máy, xe hơi, ô tô, xe đạp, lái xe, road, street, traffic, car, cars, driving, highway"),
    ("mua", "trời mưa, cơn mưa, mưa, lũ lụt, cơn bão, bão, rain, raining, storm, flood"),
    ("bang_tuyet", "bông tuyết, tuyết, băng tuyết, băng giá, nam cực, bắc cực, mùa đông, chim cánh cụt, gấu bắc cực, snow, ice, arctic, antarctica, winter, penguin"),
    ("sa_mac", "sa mạc, hoang mạc, lạc đà, desert, camel"),
    ("cho", "đi chợ, chợ, siêu thị, mua sắm, cửa hàng, giảm giá, khuyến mãi, market, supermarket, shopping, shop, store"),
    ("pho_viet", "hà nội, sài gòn, vỉa hè, quán cà phê, quán phở, quán ăn, phố cổ, cà phê, phở, bánh mì, hanoi, saigon, coffee shop, cafe"),
    ("dong_que", "việt nam, cánh đồng, đồng ruộng, ruộng, lúa, làng quê, ngôi làng, quê nhà, miền quê, nông dân, con trâu, con bò, nông trại, vietnam, farm, farmer, field, village"),
    ("co_dai", "ngày xưa, thời xưa, cổ đại, cổ xưa, đế chế, hoàng đế, nhà vua, vua, kim tự tháp, la mã, ai cập, thế kỷ, lịch sử, ancient, empire, emperor, king, pyramid, pyramids, roman, history, medieval"),
    ("the_thao", "bóng đá, đá bóng, sân cỏ, cầu thủ, trận đấu, vận động viên, thể thao, football, soccer, stadium, player, sport, sports"),
    ("nha_may", "nhà máy, công xưởng, dây chuyền, sản xuất, công nhân, máy móc, factory, machine, machines, production"),
    ("hang_dong", "hang động, trong hang, người tiền sử, cave, prehistoric"),
    ("san_khau", "sân khấu, buổi diễn, ca sĩ, khán giả, buổi hoà nhạc, stage, concert, singer, audience"),
    ("thanh_pho", "thành phố, đô thị, toà nhà, tòa nhà, thủ đô, city, town, downtown, building, buildings"),
    ("phong_khach", "phòng khách, ở nhà, trong nhà, căn nhà, ngôi nhà, nhà tôi, nhà bạn, gia đình, ti vi, tivi, living room, at home, home, house, family"),
];

const BANG: &str = "
🐈 | mèo, con mèo, mèo con | cat, cats, kitten
🐕 | chó, con chó, chó con, cún, cún con | dog, dogs, puppy
🐔 | gà, con gà, gà mái | chicken, hen
🐓 | gà trống | rooster
🦆 | vịt, con vịt | duck
🐖 | heo, lợn, con heo, con lợn | pig, pigs
🐄 | bò, con bò, bò sữa | cow, cows
🐃 | trâu, con trâu | buffalo
🐎 | ngựa, con ngựa | horse, horses
🐐 | dê, con dê | goat
🐑 | cừu, con cừu | sheep
🐒 | khỉ, con khỉ | monkey, monkeys
🦍 | vượn, khỉ đột | gorilla, ape
🐘 | voi, con voi | elephant, elephants
🐅 | hổ, con hổ, cọp, con cọp | tiger
🦁 | sư tử | lion, lions
🐻 | gấu, con gấu | bear, bears
🐼 | gấu trúc | panda
🐇 | thỏ, con thỏ | rabbit, bunny
🐀 | chuột, con chuột | mouse, mice, rat, rats
🐍 | rắn, con rắn | snake
🐟 | cá, con cá, đàn cá | fish
🦈 | cá mập | shark, sharks
🐋 | cá voi | whale, whales
🐬 | cá heo | dolphin, dolphins
🦐 | tôm, con tôm | shrimp
🦞 | tôm hùm | lobster
🦀 | cua, con cua | crab
🦑 | mực, con mực | squid
🐙 | bạch tuộc | octopus
🐦 | chim, con chim, đàn chim | bird, birds
🦅 | đại bàng | eagle
🦉 | cú mèo, con cú | owl
🕊 | bồ câu, hoà bình, hòa bình | peace, dove
🦋 | bướm, con bướm | butterfly
🐝 | ong, con ong, đàn ong | bee, bees
🐜 | kiến, con kiến, đàn kiến | ant, ants
🕷 | nhện, con nhện | spider
🦟 | muỗi, con muỗi | mosquito, mosquitoes
🪰 | ruồi, con ruồi | housefly
🪳 | gián, con gián | cockroach, cockroaches
🐸 | ếch, con ếch, cóc | frog
🐢 | rùa, con rùa, chậm, chậm chạp | turtle, slow
🐊 | cá sấu | crocodile
🦖 | khủng long | dinosaur, dinosaurs
🐉 | rồng, con rồng | dragon
🦊 | cáo, con cáo | fox
🐺 | sói, chó sói | wolf, wolves
🦌 | hươu, nai | deer
🐫 | lạc đà | camel
🐧 | chim cánh cụt | penguin, penguins
🐌 | ốc sên | snail
🐛 | con sâu, sâu bọ | worm
👶 | em bé, trẻ sơ sinh, đứa bé, sinh ra, ra đời | baby, born
🧒 | trẻ con, trẻ em, đứa trẻ, trẻ nhỏ | child, children, kid, kids
👴 | ông nội, ông ngoại, ông lão, ông cụ, người già | grandpa, old man
👵 | bà nội, bà ngoại, bà lão, bà cụ | grandma, old woman
👩 | mẹ, má, phụ nữ, cô gái, đàn bà, người vợ | mother, mom, mum, woman, wife
👨 | bố, cha, đàn ông, chàng trai, người chồng, con trai | father, dad, man, husband
🫂 | gia đình, bạn bè, đôi bạn, ôm, bố mẹ, cha mẹ, ba mẹ, vợ chồng, người thân | family, friend, friends, hug, parents
🧑‍⚕ | bác sĩ, y tá | doctor, doctors, nurse
🧑‍🏫 | giáo viên, thầy giáo, cô giáo, thầy cô, giảng bài | teacher, teachers
🧑‍🎓 | sinh viên, học sinh, tốt nghiệp | student, students, graduate
🎓 | đại học, bằng cấp | university, college, degree
👷 | công nhân, thợ xây | worker, workers
🧑‍🌾 | nông dân | farmer, farmers
👮 | cảnh sát, công an | police, policeman
🪖 | lính, quân đội, người lính, binh sĩ, quân lính | soldier, soldiers, army
👑 | vua, nhà vua, hoàng đế, hoàng gia, vương miện | king, emperor, crown, royal
👸 | công chúa, hoàng hậu, nữ hoàng | queen, princess
🧑‍🔬 | nhà khoa học, các nhà khoa học, khoa học | scientist, scientists, science
🧑‍🍳 | đầu bếp | chef
🧑‍🎤 | ca sĩ | singer
🧑‍🚀 | phi hành gia | astronaut, astronauts
🧑‍💻 | lập trình, lập trình viên | programmer, developer, coding
🕵 | thám tử, điều tra | detective
🦸 | siêu anh hùng, anh hùng | hero, superhero
🦹 | trộm, kẻ trộm, ăn trộm, tên trộm, cướp, kẻ xấu | thief, robber, villain
👻 | ma, con ma, bóng ma | ghost, ghosts
🧙 | phù thuỷ, phù thủy | wizard, witch
👽 | người ngoài hành tinh | alien, aliens
👹 | quỷ, ác quỷ, quái vật | monster, demon
🤖 | robot, rô bốt, trí tuệ nhân tạo | robot, robots, artificial intelligence
🏠 | nhà, căn nhà, ngôi nhà, về nhà, ở nhà | house, home
🏡 | làng quê, ngôi làng, quê nhà, quê hương, miền quê | village, countryside
🏫 | trường học, ngôi trường, lớp học, đi học | school, classroom
🏥 | bệnh viện | hospital
🏢 | công ty, văn phòng, toà nhà, tòa nhà, doanh nghiệp | company, office, building
🏦 | ngân hàng | bank, banks
🏪 | cửa hàng, siêu thị, cửa tiệm, bán hàng | shop, store, supermarket
🛒 | đi chợ, chợ, mua sắm, mua, giỏ hàng | buy, shopping, market
🍽 | nhà hàng, quán ăn, bữa ăn, bữa cơm, bữa tối, bữa trưa, món ăn, đói, đói bụng, đĩa | restaurant, dinner, lunch, meal, dish, hungry
😋 | ăn, ngon, ăn ngon | eat, eating, tasty, delicious
🏨 | khách sạn | hotel
🛫 | sân bay | airport
🏭 | nhà máy, ô nhiễm, khói bụi | factory, factories, pollution
⛪ | nhà thờ | church
🛕 | chùa, ngôi chùa, đền | temple
🌉 | cây cầu, chiếc cầu | bridge
🛣 | con đường, trên đường, ngoài đường, đường phố, đường cao tốc | road, street, highway
🏙 | thành phố, đô thị, hà nội, sài gòn | city, cities, hanoi, saigon
🌾 | cánh đồng, đồng ruộng, ruộng, lúa, nông nghiệp | field, wheat, rice field
⛰ | núi, ngọn núi, đỉnh núi, dãy núi, leo núi | mountain, mountains
🌋 | núi lửa, dung nham | volcano, lava
🌊 | biển, đại dương, sóng, sóng biển, lũ, lũ lụt, sóng thần | sea, ocean, wave, waves, flood
🏞 | sông, dòng sông, con sông, hồ nước, suối | river, lake, stream
🌳 | cây, cái cây, cây cối | tree, trees
🌲 | rừng, khu rừng | forest, jungle
🏜 | sa mạc, hoang mạc | desert
🏝 | hòn đảo, đảo, đảo hoang | island, islands
🏖 | bãi biển, kỳ nghỉ | beach, holiday, vacation
🌤 | trời, bầu trời | sky, weather
☁ | mây, đám mây | cloud, clouds
🌧 | mưa, cơn mưa, trời mưa | rain, raining
☀ | nắng, trời nắng, mặt trời, ánh nắng | sun, sunny, sunlight
💨 | gió, cơn gió, nhanh, tốc độ, tăng tốc | wind, fast, speed, quickly
🌪 | bão, lốc xoáy, cơn bão, vòi rồng | storm, tornado, hurricane
❄ | tuyết, mùa đông, bông tuyết, điều hoà, điều hòa, máy lạnh | snow, winter, air conditioner
🥶 | lạnh, rét, lạnh cóng | cold, freezing
🥵 | nóng, oi bức, nắng nóng | hot, heat
🌡 | nhiệt độ | temperature
⚡ | sấm sét, tia sét, điện, dòng điện, điện giật | lightning, electricity, electric, energy
🌙 | mặt trăng, trăng, ánh trăng, đêm, ban đêm, buổi tối, nửa đêm | moon, night, midnight
⭐ | ngôi sao, đánh giá | star, stars
🌍 | trái đất, thế giới, địa cầu, toàn cầu, nước ngoài | earth, world, global
🪐 | hành tinh, sao thổ | planet, planets
🌌 | vũ trụ, thiên hà, ngân hà, không gian | space, universe, galaxy
🚀 | tên lửa, tàu vũ trụ | rocket, spaceship
🛰 | vệ tinh | satellite, satellites
🕳 | lỗ đen, hố đen, cái hố | black hole, hole
📅 | tờ lịch, cuốn lịch, hạn chót, ngày tháng | calendar, deadline
🌅 | buổi sáng, sáng sớm, bình minh, hôm sau, ngày mai, sáng mai | morning, sunrise, tomorrow, next day
🌇 | hoàng hôn, buổi chiều | sunset, evening
⏰ | báo thức, thức dậy, dậy sớm, trễ giờ, đi trễ | alarm, wake up, late
⏳ | thời gian, chờ đợi, chờ | time, wait, waiting
⏱ | giây, tích tắc | second, seconds, stopwatch
🕰 | đồng hồ | clock
📜 | ngày xưa, xưa kia, thời xưa, lịch sử, truyền thuyết | history, legend, once upon a time
🏛 | cổ đại, la mã, đế chế, hy lạp, bảo tàng, nhà nước, chính phủ | ancient, empire, museum, government
💰 | tiền, tiền bạc, giàu, giàu có, tài sản, túi tiền | money, rich, wealth
💵 | lương, tiền lương, thu nhập, tiền mặt, đô la | salary, income, cash, dollar, dollars
🪙 | đồng xu, tiền xu, đồng tiền | coin, coins
💳 | thẻ tín dụng, nợ, vay, khoản nợ, trả nợ, trả góp | credit card, debt, loan
💸 | nghèo, hết tiền, cháy túi, tiêu tiền, chi tiêu, tốn tiền, tiêu xài, lãng phí | spend, spending, waste, broke, poor
🤑 | triệu phú, tỷ phú | millionaire, billionaire
🧾 | hoá đơn, hóa đơn, thuế | bill, tax, receipt
🏷 | giá, giá cả, giảm giá, khuyến mãi | price, prices, sale, discount
🐷 | tiết kiệm, để dành, heo đất | saving, savings, piggy bank
📈 | đầu tư, chứng khoán, tăng trưởng, lợi nhuận, tăng giá, cổ phiếu, lạm phát, tăng lên | invest, stock, stocks, growth, profit, inflation, increase
📉 | thua lỗ, khủng hoảng, mất giá, giảm mạnh, giảm xuống | crisis, crash, loss, decrease
🤝 | hợp tác, bắt tay, thoả thuận, thỏa thuận | deal, agreement, handshake
👍 | đồng ý, tuyệt vời, giỏi | good, great, agree
🍚 | cơm, gạo, bát cơm, chén cơm | rice
🍜 | phở, bún, mì, mì gói, mì tôm, tô phở, bát phở, tô mì, tô bún | noodles, noodle, pho
🥖 | bánh mì, ổ bánh mì | bread, baguette
🍰 | bánh, bánh ngọt, bánh kem | cake
🎂 | sinh nhật, bánh sinh nhật | birthday
🥮 | trung thu, bánh trung thu | mooncake
🍬 | kẹo, viên kẹo | candy, sweets
🍦 | kem, que kem, ăn kem | ice cream
🍫 | sô cô la, socola | chocolate
🍎 | táo, trái táo, quả táo, trái cây, hoa quả | apple, apples, fruit
🍌 | chuối, trái chuối, quả chuối | banana, bananas
🍊 | quả cam, trái cam, quýt | orange, oranges
🍉 | dưa hấu | watermelon
🥭 | xoài | mango
🥥 | dừa, trái dừa | coconut
🍇 | nho, chùm nho | grape, grapes
🍓 | dâu tây, quả dâu | strawberry
🍋 | chanh, quả chanh | lemon
🥬 | rau, rau xanh, rau củ | vegetable, vegetables
🍅 | cà chua | tomato, tomatoes
🥔 | khoai tây, khoai | potato, potatoes
🥕 | cà rốt | carrot
🌽 | ngô, bắp | corn
🌶 | ớt, trái ớt, cay | chili, spicy
🧅 | hành tây, củ hành | onion
🧄 | tỏi | garlic
🥩 | thịt, miếng thịt, thịt bò | meat, beef, steak
🍗 | đùi gà, gà rán | fried chicken
🥚 | trứng, quả trứng | egg, eggs
🥛 | sữa, ly sữa, cốc sữa | milk
🫗 | ly nước, cốc nước, ly, cốc, đổ nước | glass of water, glass, spill
💧 | nước, giọt nước, nước sạch, khát | water, drop, thirsty
🥤 | nước ngọt, uống | soda, drink
🧋 | trà sữa | milk tea, bubble tea
🍵 | trà, uống trà | tea
☕ | cà phê, ly cà phê, tách cà phê, quán cà phê, uống cà phê | coffee, cafe
🍺 | bia, uống bia | beer
🍷 | rượu, uống rượu | wine, alcohol
🧂 | muối, vị mặn, mặn | salt, salty
🍯 | mật ong | honey
🔥 | lửa, cháy, ngọn lửa, đám cháy, hoả hoạn, hỏa hoạn, đốt | fire, burn, burning
🍳 | bếp, nhà bếp, nấu ăn, nấu, chiên, chảo, nấu nướng | cook, cooking, kitchen, pan
🍲 | nồi, nồi canh, canh, súp, lẩu | soup, pot, stew
🔪 | con dao, dao | knife
🥢 | đũa, đôi đũa | chopsticks
🥣 | bát, cái bát, cái tô | bowl
🧊 | nước đá, đá lạnh, băng, viên đá, tủ lạnh | ice, fridge
🧺 | máy giặt, giặt đồ, giặt quần áo | laundry
📺 | ti vi, tivi, truyền hình | television
📱 | điện thoại, lướt điện thoại, màn hình | phone, smartphone, screen
💻 | máy tính, laptop | computer, computers, laptop
🎧 | tai nghe | headphones, earphones
🌐 | internet, mạng, trang web, trực tuyến | internet, web, website, online
💬 | mạng xã hội, tin nhắn, nhắn tin, nói, nói chuyện, trò chuyện, bình luận | social media, message, talk, say, chat, comment
🎮 | trò chơi, game, chơi game | game, games, gaming
🎬 | phim, bộ phim, xem phim, điện ảnh | movie, movies, film
🎵 | nhạc, âm nhạc, bài hát, nghe nhạc | music, song, songs
🎸 | đàn guitar, guitar | guitar
🎤 | hát, ca hát, micro | sing, singing, microphone
📚 | thư viện, học, học bài, kiến thức | library, learn, study, knowledge
📖 | sách, đọc sách, cuốn sách, đọc, câu chuyện, truyện, bài học | book, books, read, reading, story, lesson
📝 | viết, bài tập, ghi chép, ghi chú, làm bài, bài thi, kỳ thi, hợp đồng, kế hoạch | write, writing, note, notes, exam, test, plan
🖊 | bút, cây bút, bút bi | pen
📓 | cuốn vở, quyển vở, cuốn sổ, nhật ký | notebook, diary
💯 | điểm cao, điểm mười, hoàn hảo | perfect
🏍 | xe máy | motorbike, motorcycle
🚲 | xe đạp | bike, bicycle
🚗 | ô tô, xe hơi, xe, xe cộ, lái xe, chiếc xe | car, cars, drive, driving
🚌 | xe buýt, xe khách | bus
🚚 | xe tải, giao hàng | truck, delivery
🚂 | tàu hoả, tàu hỏa, xe lửa, đoàn tàu, chuyến tàu | train, trains
✈ | máy bay, chuyến bay | plane, airplane, flight
🚢 | tàu thuỷ, tàu thủy, con tàu, tàu biển | ship, ships
⛵ | thuyền, con thuyền, thuyền buồm | boat, sail
🚑 | xe cứu thương, cấp cứu | ambulance, emergency
🚒 | cứu hoả, cứu hỏa, lính cứu hoả, lính cứu hỏa | firefighter, fire truck
🚦 | đèn đỏ, đèn giao thông, kẹt xe, tắc đường, giao thông | traffic, traffic light, traffic jam
⛽ | xăng, đổ xăng | gas, fuel, petrol
🛢 | dầu mỏ, dầu | oil
💡 | đèn, bóng đèn, ý tưởng, sáng kiến, sáng tạo, phát minh, câu trả lời, đáp án, ánh sáng, mẹo | light, idea, ideas, answer, invention, tip, tips
🕯 | nến, ngọn nến | candle
🔋 | pin, cục pin, sạc, sạc pin, năng lượng | battery, charge
🔌 | ổ cắm, cắm điện, phích cắm | plug, socket
🪑 | ghế, cái ghế, ngồi | chair, sit, sitting
🛏 | giường, gối, chăn | bed, pillow, blanket
🛋 | sofa, ghế sofa, phòng khách | sofa, couch, living room
🚪 | cửa, cánh cửa, mở cửa, đóng cửa | door
🪟 | cửa sổ | window
🔑 | chìa khoá, chìa khóa, bí quyết | key, keys
🔒 | ổ khoá, ổ khóa, bảo mật, mật khẩu | lock, password, security
🤫 | bí mật, im lặng, yên lặng | secret, secrets, silent, quiet
📦 | hộp, cái hộp, thùng, gói hàng, kiện hàng | box, package
🎒 | ba lô, balo, cặp sách | backpack, bag
👜 | túi xách, cái túi | handbag, purse
👕 | áo, cái áo, quần áo, áo thun | shirt, clothes
👖 | quần, cái quần | trousers, pants, jeans
👟 | giày, đôi giày | shoe, shoes
🧢 | mũ, cái mũ | cap, hat
👒 | nón lá, cái nón, nón | straw hat, leaf hat
👓 | kính, mắt kính, cận thị | glasses
☂ | cái ô, che ô, cái dù, che mưa | umbrella
💍 | nhẫn, cưới, kết hôn, cầu hôn | ring, marry, wedding ring
💎 | kim cương, đá quý, giá trị, quý giá | diamond, diamonds, value, valuable
👗 | váy, cái váy, đầm | dress
🧠 | não, bộ não, trí nhớ, trí óc, thông minh, ghi nhớ, tâm lý | brain, memory, smart, mind, psychology
👁 | mắt, con mắt, đôi mắt | eye, eyes
👀 | nhìn, nhìn thấy, quan sát, xem | look, looking, watch, see
👃 | mũi, ngửi, mùi | nose, smell
👄 | miệng, môi | mouth, lips
👅 | lưỡi, nếm | tongue, taste
👂 | tai, nghe, lắng nghe, nghe thấy | ear, ears, hear, listen
🦷 | răng, hàm răng | tooth, teeth
🪥 | đánh răng, bàn chải | toothbrush
✋ | tay, bàn tay | hand, hands
🦶 | bàn chân, chân, đôi chân | foot, feet, leg, legs
❤ | yêu, tình yêu, thích | love, like
🫀 | tim, trái tim, nhịp tim, quả tim | heart, heartbeat
🫁 | phổi, hít thở, thở | lungs, breathe, breath
🦴 | xương, bộ xương, khung xương | bone, bones, skeleton
🩸 | máu, giọt máu, mạch máu | blood
💪 | cơ bắp, sức mạnh, mạnh mẽ, khoẻ mạnh, khỏe mạnh, sức khoẻ, sức khỏe, tập gym | muscle, strong, strength, healthy, health
😴 | ngủ, giấc ngủ, buồn ngủ, đi ngủ, ngủ gật, ngủ say | sleep, sleeping, asleep, sleepy
🥱 | ngáp | yawn, yawning
😵 | mất ngủ, thức khuya, chóng mặt | dizzy, sleepless
💭 | mơ, giấc mơ, ước mơ | dream, dreams
🏃 | chạy, chạy bộ, chạy trốn, bỏ chạy | run, running, escape
🚶 | đi bộ, bước đi | walk, walking
🤸 | nhảy, tập thể dục, thể dục, vận động | jump, exercise, workout
🏊 | bơi, bơi lội | swim, swimming
🪽 | bay, biết bay, bay lên | fly, flying, wings
😭 | khóc, bật khóc, nước mắt | cry, crying, tears
😂 | cười, buồn cười, bật cười, hài hước | laugh, funny, joke
😠 | giận, tức giận, nổi giận, bực, cáu, ghét | angry, anger, hate
😢 | buồn, nỗi buồn, cô đơn | sad, lonely
😄 | vui, vui vẻ, hạnh phúc, niềm vui | happy, happiness, joy, fun
😱 | sợ, sợ hãi, hoảng sợ, nỗi sợ, hoảng loạn, cú sốc | scared, afraid, fear, scary, panic
😮 | ngạc nhiên, bất ngờ, kinh ngạc | surprise, surprised, shocked, amazing
😰 | lo lắng, căng thẳng, áp lực, lo sợ | worried, stress, anxiety, nervous
😫 | mệt, mệt mỏi, kiệt sức | tired, exhausted
😐 | chán, nhàm chán, buồn chán | bored, boring
🤔 | nghĩ, suy nghĩ, tự hỏi, phân vân, thắc mắc | think, thinking, wonder
😷 | ho, khẩu trang | mask, cough
🤧 | hắt hơi, sổ mũi | sneeze
🤒 | bệnh, ốm, sốt, cảm cúm, bị bệnh, căn bệnh | sick, ill, disease, fever
🤕 | đau, đau đầu, nhức đầu, bị thương, chấn thương | pain, hurt, headache, injury
💊 | thuốc, viên thuốc, uống thuốc | medicine, pill, pills, drug
💉 | vắc xin, tiêm, tiêm chủng | vaccine, injection
🦠 | virus, vi khuẩn, vi rút, dịch bệnh, đại dịch, vi trùng, tế bào | virus, bacteria, germs, pandemic, cell, cells
💼 | làm việc, công việc, đi làm, việc làm, nghề, sự nghiệp, kinh doanh, sếp | work, working, job, career, business, boss
🛌 | nghỉ ngơi, nằm | rest, lie down
🧍 | cơ thể, thân thể, đứng | body, standing
🧘 | thư giãn, thiền, yoga, bình tĩnh | relax, meditation, calm
🥊 | đánh nhau, đánh, đấm | fight, punch
⚔ | chiến tranh, trận chiến, chiến đấu, đánh trận | war, battle
🔫 | súng, khẩu súng | gun
💣 | bom, quả bom | bomb
💥 | nổ, vụ nổ, tai nạn, va chạm, vỡ | explosion, explode, accident, break, broken
🛡 | bảo vệ, lá chắn, phòng thủ, an toàn | protect, shield, safe, safety, defense
💀 | chết, cái chết, đầu lâu | death, dead, die, skull
🪦 | qua đời, ngôi mộ, nấm mộ | grave, tomb
⛓ | nhà tù, ngồi tù, bỏ tù | prison, jail
⚖ | cân bằng, công bằng, luật, luật pháp, pháp luật, toà án, tòa án | law, court, justice, balance
⚽ | bóng đá, đá bóng, cầu thủ, trận đấu, quả bóng, trái bóng | football, soccer, ball, match
🏀 | bóng rổ | basketball
🏸 | cầu lông | badminton
♟ | cờ vua, nước cờ, chiến lược | chess, strategy
🏆 | giải thưởng, cúp, chiến thắng, vô địch, nhà vô địch, thắng, thành công | win, winner, victory, champion, success, trophy, award
🥇 | huy chương, số một, hạng nhất, đứng đầu | medal, number one, first place
🎁 | quà, món quà, quà tặng, tặng quà | gift, present
🎉 | ăn mừng, tiệc, bữa tiệc, lễ hội, chúc mừng | party, celebrate, festival, congratulations
🧧 | tết, lì xì, năm mới | lunar new year
🎆 | pháo hoa, giao thừa | fireworks, new year
🎄 | giáng sinh, noel | christmas
💒 | đám cưới | wedding
🌸 | hoa đào, hoa anh đào, mùa xuân | spring, blossom
🌼 | hoa, bông hoa | flower, flowers
🌹 | hoa hồng | rose, roses
🪷 | hoa sen, bông sen | lotus
🍃 | lá, chiếc lá, lá cây | leaf, leaves
🍂 | lá rụng, mùa thu, lá khô | autumn
🌱 | hạt giống, mầm, nảy mầm, trồng cây, cây non | seed, seeds, plant, grow
🌿 | cỏ, bãi cỏ | grass, herb
🍄 | nấm, cây nấm | mushroom
🌵 | xương rồng | cactus
❓ | câu hỏi, hỏi | question, questions, ask
✅ | đúng, chính xác, hoàn thành | correct, right, done, complete
❌ | sai, sai lầm, thất bại | wrong, mistake, fail, failure
⚠ | cảnh báo, chú ý, cẩn thận, nguy hiểm, rủi ro | warning, danger, dangerous, careful, risk
🚫 | cấm, không được phép | forbidden, banned
🔍 | tìm, tìm kiếm, tìm thấy, khám phá, phát hiện, sự thật | search, find, found, discover, explore, truth
🔬 | nghiên cứu, thí nghiệm, kính hiển vi | research, experiment, microscope
🧪 | hoá học, hóa học, hoá chất, hóa chất, phòng thí nghiệm | chemistry, chemical, laboratory
🧬 | gen, adn, dna, di truyền, tiến hoá, tiến hóa | gene, genes, evolution
🔭 | kính thiên văn | telescope
🧲 | nam châm, từ trường, thu hút | magnet, attract
⚙ | máy móc, cỗ máy, bánh răng, vận hành, hoạt động, hệ thống | machine, machines, system, gear, engine
🔧 | sửa chữa, sửa | fix, repair
🔨 | cái búa, búa | hammer
🏗 | xây dựng, xây, công trình | build, construction
🗺 | bản đồ, đất nước, lãnh thổ | map, country
🧭 | la bàn, phương hướng, lạc đường | compass, lost, direction
📍 | địa điểm, vị trí | place, location
🇻🇳 | việt nam, người việt | vietnam, vietnamese
🇺🇸 | nước mỹ, người mỹ, hoa kỳ, ở mỹ | america, american, usa
🇨🇳 | trung quốc | china, chinese
🇯🇵 | nhật bản, người nhật, nước nhật | japan, japanese
🇰🇷 | hàn quốc | korea, korean
🇫🇷 | nước pháp, người pháp | france, french
🇬🇧 | nước anh, người anh | england, britain, british
🇹🇭 | thái lan | thailand
🇷🇺 | nước nga | russia
🇮🇳 | ấn độ | india
🇩🇪 | nước đức, người đức | germany
👏 | vỗ tay, hoan hô | clap, applause
📞 | gọi điện, cuộc gọi | call, phone call
📸 | chụp ảnh, máy ảnh, bức ảnh, tấm ảnh, chụp hình | photo, camera, picture
🎥 | quay phim, video, quay video | video, videos
🧹 | dọn dẹp, quét nhà, cây chổi, lau nhà | clean up, sweep
🗑 | rác, thùng rác, vứt, vứt đi | trash, garbage, throw away
🚽 | nhà vệ sinh, toilet, bồn cầu | toilet
🚿 | tắm, tắm rửa | shower
🧼 | rửa tay, xà phòng, rửa, sạch sẽ | soap, wash, clean
🎈 | bong bóng, bóng bay | balloon, balloons
🛗 | thang máy | elevator, lift
🪜 | cái thang, leo, leo trèo | ladder, climb
🐞 | lỗi, bọ rùa | bug, error
🌈 | cầu vồng | rainbow
🫨 | động đất, rung lắc | earthquake, shake
♻ | tái chế, môi trường | recycle, recycling, environment
🧴 | chai nhựa, đồ nhựa, nhựa, kem chống nắng | plastic, sunscreen
🛟 | giải cứu, cứu, cứu người, cứu hộ | rescue, save
🙏 | cảm ơn, cầu nguyện | thank you, thanks, pray
👋 | xin chào, tạm biệt, chào | hello, goodbye, hi
🔄 | thay đổi, lặp lại, vòng lặp | change, repeat, again
🎯 | mục tiêu, mục đích, tập trung | goal, target, focus
🧩 | mảnh ghép, câu đố, giải đố | puzzle
🪤 | bẫy, cái bẫy, cạm bẫy, lừa, lừa đảo | trap, scam
🎲 | xúc xắc, may rủi, xác suất | dice, probability
🍀 | may mắn | luck, lucky
🔮 | dự đoán, tương lai, tiên tri | future, predict
🪄 | phép thuật, phép màu, ảo thuật | magic
📰 | tin tức, tờ báo, báo chí | news, newspaper
📢 | thông báo, quảng cáo, loa | announce, advertisement, ads
🧳 | du lịch, vali, chuyến đi, hành lý | travel, trip, luggage
🎣 | câu cá | fishing
🎡 | công viên, khu vui chơi | park, amusement park
🗿 | bức tượng, bí ẩn, kỳ lạ | statue, mystery, strange
⛏ | khai thác, đào mỏ, đào | dig, mining
🪨 | hòn đá, tảng đá, viên đá cuội | rock, stone, stones
🪵 | gỗ, khúc gỗ | wood
🧱 | gạch, bức tường, tường | brick, wall
🪶 | lông vũ, nhẹ | feather
🧸 | đồ chơi, gấu bông | toy, toys
🪁 | thả diều, con diều, cánh diều | kite
🎨 | vẽ, màu sắc, nghệ thuật, hoạ sĩ, họa sĩ | draw, paint, art, artist, color
🖼 | bức tranh, tranh | painting
✂ | cái kéo | scissors
📏 | thước, đo, chiều dài | ruler, measure, length
🧮 | tính toán, toán, toán học, con số | math, calculate, numbers
💔 | chia tay, thất tình | breakup, heartbroken
💋 | hôn, nụ hôn | kiss
😇 | thiên thần, tử tế, tốt bụng | angel, kind
🌑 | bóng tối | darkness, dark
✉ | bức thư, lá thư, thư, email | letter, email, mail
🔔 | cái chuông, chuông | bell
🏋 | nặng, nâng tạ, tập tạ | heavy, weight
🐾 | dấu chân, động vật, loài vật, thú cưng | animal, animals, pet, pets
 | người, biến mất, màu xanh, màu đỏ, màu vàng, màu trắng, màu đen, màu tím, màu hồng, bình thường, hành động, đầu tiên, bắt đầu, mặt khác, chân thành, kết quả, hiệu quả, quả thật, thật ra, trái lại, trái với, hoa mắt, tay nghề, cá nhân, cá tính, kiến trúc, ma sát, đàn áp, trống rỗng, vì sao, tại sao, làm sao, ra sao, người ta, mọi người, con người, một người, mỗi người, nhà bạn, nhà tôi, nhiều người, người khác, tay lái, chân trời, mẹo vặt, cỏ dại, lá phổi, trời ơi, cả nước, nước nào, thi thoảng, nghe nói, nghe như, xem ra, xem như, thấy rằng, thích hợp, thích nghi, yêu cầu, cười chê, đau khổ, cây số, cây vàng, xe ôm, nấu chảy, chết tiệt, vui lòng, buồn thay, hôm nay, mỗi ngày, hằng ngày, hàng ngày, một trăm, hành vi, hành trình, hành lang, hành khách, hành chính, thực hành, tiến hành, điều hành, hiện hành, hành hạ, ban hành, thi hành, phát hành, chấp hành, đồng hành, bạo hành, song hành, hành nghề, lưu hành, cú đấm, cú ngã, cú đá, cú nhảy, cú va, cú hích, một cú, báo cáo, cảnh cáo, tố cáo, bị cáo, thông cáo, chân thật, chân thực, chân lý, chân không, chân dung, bơ vơ, bơ phờ, ưu tiên, tổ tiên, tiên tiến, tiên đoán, tiên phong, trước tiên, thần kinh, tinh thần, thần thoại, thần tượng, tâm thần, thần tốc, xuất thần, tất cả, tất nhiên, tất bật, hoàn tất, tất yếu, gạch đầu dòng, dù, mặc dù, dẫu, thang điểm, thang đo, gương mặt, tấm gương, noi gương, xô đẩy, cánh tay, kéo, kéo dài, kéo theo, lôi kéo, cộng đồng, công cộng, cộng tác, cộng hưởng, trừ, trừ khi, ngoại trừ, loại trừ, tinh hoa, hoa văn, đào tạo, đào thải, cúp điện, cúp máy, chuột rút, xấu hổ, hổ thẹn, rắn chắc, chất rắn, cứng rắn, ý kiến, chứng kiến, kiến nghị, dự kiến, định kiến, kiến tạo, thành kiến, cá cược, cá biệt, cá thể, ra mắt, trước mắt, chớp mắt, mắt xích, thiên tai, tai hại, tai hoạ, tai họa, tai tiếng, tai biến, mũi nhọn, ví dụ, ví như, ví von, ma thuật, ma trận, kiên nhẫn, nhẫn nại, tàn nhẫn, lịch sự, thanh lịch, chính sách, danh sách, báo động, báo hiệu, dự báo, báo thù, từ khoá, từ khóa, khoá học, khóa học, lỗ vốn, lỗ hổng, chỗ trống, khoảng trống, để trống, trống trải, quấn quýt, cảm giác, giác quan | right now, on time, in time, every time, for example, look like, looks like
";

#[cfg(test)]
mod thu {
    #[test]
    fn khong_trung() {
        let mut co = std::collections::HashMap::new();
        super::moi_tu(|h, t, anh| {
            assert!(t.split_whitespace().count() <= 4, "«{t}» dài quá");
            if let Some(cu) = co.insert((t, anh), h) {
                assert_eq!(cu, h, "«{t}» có hai hình");
            }
        });
        assert!(co.len() > 1200);
    }
}
