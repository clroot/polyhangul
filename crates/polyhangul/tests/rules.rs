//! 어문 규정에 실린 용례와 자주 쓰는 말로 발음과 로마자를 확인한다.

use polyhangul::{pronounce, romanize};

fn check(name: &str, table: &str, f: impl Fn(&str) -> String) {
    let words: Vec<&str> = table.split_whitespace().collect();
    assert_eq!(words.len() % 2, 0, "{name}: 짝이 맞지 않는다");
    let wrong: Vec<String> = words
        .chunks(2)
        .filter(|p| f(p[0]) != p[1])
        .map(|p| format!("{} → {} (기대값 {})", p[0], f(p[0]), p[1]))
        .collect();
    assert!(wrong.is_empty(), "{name} {}/{}개 틀림: {wrong:#?}", wrong.len(), words.len() / 2);
}

#[test]
fn standard_pronunciation() {
    check(
        "표준 발음법",
        "가져 가저 다쳐 다처 묻혀 무처 희망 히망 띄어쓰기 띠어쓰기 의사 의사
         닦다 닥따 키읔 키윽 옷 옫 있다 읻따 젖 젇 솥 솓 덮다 덥따 넋 넉 앉다 안따
         여덟 여덜 넓다 널따 핥다 할따 값 갑 없다 업따 밟다 밥따 밟소 밥쏘 밟지 밥찌
         밟는 밤는 밟게 밥께 밟고 밥꼬 넓죽하다 넙쭈카다 넓둥글다 넙뚱글다 닭 닥 맑다 막따
         삶 삼 젊다 점따 읊다 읍따 맑게 말께 묽고 물꼬 얽거나 얼꺼나 흙과 흑꽈
         놓고 노코 좋던 조턴 쌓지 싸치 많고 만코 닳지 달치 각하 가카 먹히다 머키다
         밝히다 발키다 맏형 마텽 좁히다 조피다 넓히다 널피다 꽂히다 꼬치다 앉히다 안치다
         닿소 다쏘 많소 만쏘 싫소 실쏘 놓는 논는 쌓네 싼네 않네 안네 뚫네 뚤레 낳은 나은
         놓아 노아 많아 마나 싫어도 시러도 깎아 까까 옷이 오시 있어 이써 낮이 나지 꽂아 꼬자
         밭에 바테 앞으로 아프로 덮이다 더피다 넋이 넉씨 앉아 안자 닭을 달글 젊어 절머
         핥아 할타 읊어 을퍼 값을 갑쓸 없어 업써 맛없다 마덥따 겉옷 거돋 헛웃음 허두슴
         값어치 가버치 디귿이 디그시 지읒이 지으시 치읓이 치으시 키읔이 키으기 티읕이 티으시
         피읖이 피으비 히읗이 히으시 굳이 구지 미닫이 미다지 땀받이 땀바지 밭이 바치
         벼훑이 벼훌치 굳히다 구치다 닫히다 다치다 먹는 멍는 국물 궁물 깎는 깡는 키읔만 키응만
         몫몫이 몽목씨 긁는 긍는 흙만 흥만 닫는 단는 짓는 진는 옷맵시 온맵씨 있는 인는 맞는 만는
         젖멍울 전멍울 쫓는 쫀는 꽃망울 꼰망울 붙는 분는 잡는 잠는 밥물 밤물 앞마당 암마당
         없는 엄는 담력 담녁 침략 침냑 강릉 강능 항로 항노 대통령 대통녕 막론 망논 협력 혐녁
         난로 날로 신라 실라 천리 철리 광한루 광할루 대관령 대괄령 칼날 칼랄 물난리 물랄리
         줄넘기 줄럼끼 뚫는 뚤른 의견란 의견난 생산량 생산냥 공권력 공꿘녁 횡단로 횡단노
         국밥 국빱 깎다 깍따 넋받이 넉빠지 삯돈 삭똔 닭장 닥짱 칡범 칙뻠 뻗대다 뻗때다
         옷고름 옫꼬름 꽂고 꼳꼬 꽃다발 꼳따발 낯설다 낟썰다 밭갈이 받까리 곱돌 곱똘 덮개 덥깨
         옆집 엽찝 읊조리다 읍쪼리다 값지다 갑찌다 앉고 안꼬 얹다 언따 닮고 담꼬 껴안다 껴안따
         갈등 갈뜽 발전 발쩐 문고리 문꼬리 눈동자 눈똥자 강가 강까
         솜이불 솜니불 홑이불 혼니불 막일 망닐 삯일 상닐 맨입 맨닙 꽃잎 꼰닙 내복약 내봉냑
         한여름 한녀름 색연필 생년필 직행열차 지캥녈차 늑막염 능망념 콩엿 콩녇 담요 담뇨
         눈요기 눈뇨기 영업용 영엄뇽 식용유 시굥뉴 밤윷 밤뉻 솔잎 솔립 설익다 설릭따 물약 물략
         불여우 불려우 서울역 서울력 물엿 물렫 휘발유 휘발류 송별연 송벼련 깻잎 깬닙
         나뭇잎 나문닙 베갯잇 베갠닏 도리깻열 도리깬녈 뒷윷 뒨뉻",
        pronounce,
    );
}

/// 낱말을 모르면 규칙을 적용하지 말아야 하는 말.
#[test]
fn everyday_words() {
    check(
        "일상어",
        "한국 한국 감기 감기 안개 안개 인기 인끼 인기척 인기척 목요일 모교일 금요일 그묘일
         월요일 워료일 일요일 이료일 번역 버녁 공유 공유 동영상 동영상 강요 강요 작용 자굥
         활용 화룡 학용품 하굥품 석유 서규 국영 구경 촬영 촤령 한약 하냑 면역 며녁 환영 화녕
         독약 도갹 필요 피료 참여 차며 생일 생일 전기 전기 친구 친구 준비 준비 간단 간단
         남자 남자 삼겹살 삼겹쌀 음식 음식 언제 언제 전주 전주 군대 군대 중요 중요 통영 통영
         경영 경영 안경 안경 건강 건강 반대 반대 연구 연구 문제 문제 꽃잎이 꼰니피",
        pronounce,
    );
}

#[test]
fn official_romanization() {
    check(
        "로마자 표기법",
        "구미 gumi 영동 yeongdong 백암 baegam 옥천 okcheon 합덕 hapdeok 호법 hobeop 월곶 wolgot
         벚꽃 beotkkot 한밭 hanbat 구리 guri 설악 seorak 칠곡 chilgok 임실 imsil 울릉 ulleung
         대관령 daegwallyeong 백마 baengma 신문로 sinmunno 종로 jongno 왕십리 wangsimni
         별내 byeollae 신라 silla 학여울 hangnyeoul 알약 allyak 해돋이 haedoji 같이 gachi
         맞히다 machida 좋고 joko 놓다 nota 잡혀 japyeo 낳지 nachi 묵호 mukho 집현전 jiphyeonjeon
         압구정 apgujeong 낙동강 nakdonggang 죽변 jukbyeon 낙성대 nakseongdae 합정 hapjeong
         팔당 paldang 샛별 saetbyeol 울산 ulsan 광희문 gwanghuimun 촉석루 chokseongnu
         독립문 dongnimmun 속리산 songnisan 경복궁 gyeongbokgung 극락전 geungnakjeon
         공권력 gonggwonnyeok",
        romanize,
    );
}
