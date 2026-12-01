use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::collections::HashMap;
const W:f32=1280.0;const H:f32=720.0;const HAND_SIZE:usize=8;const MAX_PLAY:usize=5;const MAX_ANTE:u8=8;
#[derive(Clone,Copy,PartialEq)]enum Screen{Menu,Playing,Shop,Help,Settings,Paused,GameOver,RivalWon,Victory}
#[derive(Clone,Copy)]struct Card{rank:u8,suit:u8,selected:bool}
#[derive(Clone)]struct Joker{id:u8,name:&'static str,desc:&'static str,cost:i32}
impl Joker{fn new(id:u8)->Self{let(n,d)=match id{0=>("LOOSE CHANGE","+30 chips on every hand"),1=>("QUICK STUDY","+8 Mult on every hand"),2=>("POCKET ACE","+45 chips when an Ace scores"),3=>("AFTER IMAGE","x1.5 Mult at the end"),4=>("RED THREAD","+4 Mult for each red card"),5=>("HOUSE EDGE","+25 chips per face card"),6=>("OVERTHINKER","+6 Mult per card played"),_=>("LUCKY SEVEN","+77 chips when a 7 is played")};Self{id,name:n,desc:d,cost:6}}fn tint(&self)->Color{match self.id{0=>rgb(0xF2B84B),1=>rgb(0x54D6B0),2=>rgb(0xE36A82),3=>rgb(0xA58BFF),4=>rgb(0xF078A8),5=>rgb(0x66A7E8),6=>rgb(0xE58D54),_=>rgb(0xD9D56D)}}}

#[derive(Clone)]
struct Rival {
    name: &'static str,
    score: u64,
    hands: i32,
    deck: Vec<Card>,
    discard: Vec<Card>,
    hand: Vec<Card>,
    last_hand: String,
    last_gain: u64,
}
impl Rival {
    fn new() -> Self {
        Self { name: "THE HOUSEBOT", score: 0, hands: 4, deck: vec![], discard: vec![], hand: vec![], last_hand: "WAITING".into(), last_gain: 0 }
    }
    fn reset(&mut self) {
        self.score = 0; self.hands = 4; self.deck.clear(); self.discard.clear(); self.hand.clear();
        self.last_hand = "WAITING".into(); self.last_gain = 0;
        for suit in 0..4 { for rank in 2..=14 { self.deck.push(Card { rank, suit, selected: false }); } }
        shuffle(&mut self.deck);
        self.draw();
    }
    fn draw(&mut self) {
        while self.hand.len() < HAND_SIZE {
            if self.deck.is_empty() && !self.discard.is_empty() {
                self.deck = std::mem::take(&mut self.discard);
                shuffle(&mut self.deck);
            }
            if let Some(mut card) = self.deck.pop() { card.selected = false; self.hand.push(card); } else { break; }
        }
    }
    fn take_turn(&mut self, target: u64, ante: u8) {
        if self.hands <= 0 || self.score >= target { return; }
        self.hands -= 1;
        let mut best_score = 0.0_f32;
        let mut best = [0usize, 1, 2, 3, 4];
        for a in 0..self.hand.len() {
            for b in (a+1)..self.hand.len() {
                for c in (b+1)..self.hand.len() {
                    for d in (c+1)..self.hand.len() {
                        for e in (d+1)..self.hand.len() {
                            let chosen = [self.hand[a], self.hand[b], self.hand[c], self.hand[d], self.hand[e]];
                            let (_, chips, mult) = evaluate(&chosen);
                            let rank_chips: f32 = chosen.iter().map(|card| card.rank as f32 * 2.0).sum();
                            // The rival gets sharper as the Antes climb, but has no Joker bonuses.
                            let pressure = 1.0 + (ante.saturating_sub(1) as f32 * 0.035);
                            let value = (chips + rank_chips) * mult * pressure;
                            if value > best_score {
                                best_score = value;
                                best = [a, b, c, d, e];
                            }
                        }
                    }
                }
            }
        }
        let chosen = [self.hand[best[0]], self.hand[best[1]], self.hand[best[2]], self.hand[best[3]], self.hand[best[4]]];
        let (name, chips, mult) = evaluate(&chosen);
        let rank_chips: f32 = chosen.iter().map(|card| card.rank as f32 * 2.0).sum();
        let pressure = 1.0 + (ante.saturating_sub(1) as f32 * 0.035);
        let gained = ((chips + rank_chips) * mult * pressure).round().max(0.0) as u64;
        self.score = self.score.saturating_add(gained);
        self.last_hand = name.to_uppercase();
        self.last_gain = gained;

        let mut next = Vec::with_capacity(HAND_SIZE);
        for (index, card) in self.hand.drain(..).enumerate() {
            if best.contains(&index) { self.discard.push(card); } else { next.push(card); }
        }
        self.hand = next;
        self.draw();
    }
}

struct Game{screen:Screen,ante:u8,blind:u8,money:i32,score:u64,target:u64,hands:i32,discards:i32,deck:Vec<Card>,discard:Vec<Card>,hand:Vec<Card>,jokers:Vec<Joker>,offers:Vec<Joker>,bought:[bool;2],selected_joker:Option<usize>,rival:Rival,last_hand:String,last_gain:u64,message:String,shake:bool,scanlines:bool,high_score:u64,run_wins:u32}
impl Game{
fn new()->Self{Self{screen:Screen::Menu,ante:1,blind:0,money:10,score:0,target:300,hands:4,discards:3,deck:vec![],discard:vec![],hand:vec![],jokers:vec![],offers:vec![],bought:[false;2],selected_joker:None,rival:Rival::new(),last_hand:"READY?".into(),last_gain:0,message:"A little luck. A lot of nerve.".into(),shake:true,scanlines:false,high_score:0,run_wins:0}}
fn start(&mut self){self.ante=1;self.blind=0;self.money=10;self.score=0;self.jokers.clear();self.run_wins=0;self.rival=Rival::new();self.enter_blind();self.screen=Screen::Playing;}
fn blind_name(&self)->&'static str{match self.blind{0=>"SMALL BLIND",1=>"BIG BLIND",_=>"BOSS BLIND"}}
fn boss_id(&self)->u8{self.ante.saturating_sub(1)%5}
fn boss_name(&self)->&'static str{match self.boss_id(){0=>"THE SILENCE",1=>"RED ALERT",2=>"SHORT STACK",3=>"THE MIRROR",_=>"COLD READ"}}
fn boss_rule(&self)->&'static str{match self.boss_id(){0=>"Face cards score no chips.",1=>"Hearts and diamonds are debuffed.",2=>"Play at most 3 cards at once.",3=>"Base Mult is reduced by 2.",_=>"Discards are disabled."}}
fn enter_blind(&mut self){let base=300.0*1.55_f64.powi(self.ante as i32-1);self.target=(base*(1.0+self.blind as f64*0.78))as u64;self.score=0;self.hands=4;self.discards=3;self.last_hand="MAKE YOUR MOVE".into();self.last_gain=0;self.message=format!("{}  //  ANTE {}",self.blind_name(),self.ante);self.deck.clear();self.discard.clear();self.hand.clear();for s in 0..4{for r in 2..=14{self.deck.push(Card{rank:r,suit:s,selected:false});}}shuffle(&mut self.deck);self.draw();self.rival.reset();}
fn draw(&mut self){while self.hand.len()<HAND_SIZE{if self.deck.is_empty()&&!self.discard.is_empty(){self.deck=std::mem::take(&mut self.discard);shuffle(&mut self.deck);}if let Some(mut c)=self.deck.pop(){c.selected=false;self.hand.push(c)}else{break}}}
fn selected(&self)->usize{self.hand.iter().filter(|c|c.selected).count()}
fn toggle(&mut self,i:usize){if i>=self.hand.len(){return}if self.hand[i].selected{self.hand[i].selected=false}else if self.selected()<MAX_PLAY{self.hand[i].selected=true}else{self.message="A hand can contain up to five cards.".into();}}
fn sort(&mut self){self.hand.sort_by(|a,b|a.rank.cmp(&b.rank).then(a.suit.cmp(&b.suit)));self.message="THE DECK IS IN ORDER.".into();}
fn play(&mut self){let chosen:Vec<Card>=self.hand.iter().copied().filter(|c|c.selected).collect();if chosen.is_empty(){self.message="Pick at least one card first.".into();return}if self.blind==2&&self.boss_id()==2&&chosen.len()>3{self.message="SHORT STACK: this boss allows only 3 cards.".into();return}
self.hands-=1;let(name,base_chips,base_mult)=evaluate(&chosen);let mut chips=base_chips+chosen.iter().map(|c|c.rank as f32*2.0).sum::<f32>();let mut mult=base_mult;let mut xm=1.0;let mut valid=0;let mut ace=false;let mut seven=false;
for c in &chosen{let disabled=self.blind==2&&((self.boss_id()==0&&c.rank>=11)||(self.boss_id()==1&&c.suit<=1));if !disabled{valid+=1;ace|=c.rank==14;seven|=c.rank==7;if c.rank>=11{chips+=25.0*self.jokers.iter().filter(|j|j.id==5).count()as f32;}if c.suit<=1{mult+=4.0*self.jokers.iter().filter(|j|j.id==4).count()as f32;}mult+=6.0*self.jokers.iter().filter(|j|j.id==6).count()as f32;}}
if valid==0{chips=0.0;self.message="THE BOSS DEBUFFED EVERY CARD IN THAT HAND.".into()}else{for j in &self.jokers{match j.id{0=>chips+=30.0,1=>mult+=8.0,2 if ace=>chips+=45.0,3=>xm*=1.5,7 if seven=>chips+=77.0,_=>{}}}if self.blind==2&&self.boss_id()==3{mult=(mult-2.0).max(1.0);}}
let gain=(chips.max(0.0)*mult.max(1.0)*xm).round()as u64;self.score=self.score.saturating_add(gain);self.last_hand=name.to_uppercase();self.last_gain=gain;self.message=format!("{}  //  +{}",self.last_hand,gain);
let mut rest=Vec::new();for c in self.hand.drain(..){if c.selected{self.discard.push(Card{selected:false,..c})}else{rest.push(c)}}self.hand=rest;self.draw();
self.rival.take_turn(self.target,self.ante);
if self.score>=self.target{self.money+=4+self.hands.max(0);self.money+=(self.money/5).min(3);self.run_wins+=1;self.high_score=self.high_score.max(self.score);self.prepare_shop();self.screen=Screen::Shop}
else if self.rival.score>=self.target{self.screen=Screen::RivalWon}
else if self.hands<=0{self.high_score=self.high_score.max(self.score);self.screen=Screen::GameOver}}
fn discard_selected(&mut self){if self.blind==2&&self.boss_id()==4{self.message="COLD READ: the boss has locked your discards.".into();return}if self.discards<=0{self.message="NO DISCARDS LEFT.".into();return}if self.selected()==0{self.message="Choose cards to discard.".into();return}self.discards-=1;let mut rest=Vec::new();for c in self.hand.drain(..){if c.selected{self.discard.push(Card{selected:false,..c})}else{rest.push(c)}}self.hand=rest;self.draw();self.message="DISCARDED. THE HOUSE DEALS AGAIN.".into();}
fn prepare_shop(&mut self){let mut ids=vec![];while ids.len()<2{let id=gen_range(0,8)as u8;if !ids.contains(&id){ids.push(id)}}self.offers=ids.into_iter().map(Joker::new).collect();self.bought=[false;2];self.selected_joker=None;}
fn buy(&mut self,i:usize){if i>=2||self.bought[i]{return}if self.money<self.offers[i].cost{self.message="NOT ENOUGH CASH.".into();return}if self.jokers.len()>=5{self.message="YOUR JOKER RACK IS FULL.".into();return}self.money-=self.offers[i].cost;self.jokers.push(self.offers[i].clone());self.bought[i]=true;self.message="A NEW EDGE. USE IT WELL.".into();}
fn reroll(&mut self){if self.money<5{self.message="REROLL COSTS $5.".into();return}self.money-=5;self.prepare_shop();self.message="THE HOUSE SHUFFLES THE SHELF.".into();}
fn sell(&mut self){if let Some(i)=self.selected_joker{if i<self.jokers.len(){self.jokers.remove(i);self.money+=3;self.selected_joker=None;self.message="SOLD FOR $3.".into();}}}
fn leave_shop(&mut self){if self.blind==2{self.ante+=1;if self.ante>MAX_ANTE{self.screen=Screen::Victory;return}self.blind=0}else{self.blind+=1}self.enter_blind();self.screen=Screen::Playing;}
}
fn shuffle<T>(v:&mut Vec<T>){for i in(1..v.len()).rev(){let j=gen_range(0,i+1);v.swap(i,j);}}
fn evaluate(cards:&[Card])->(String,f32,f32){let mut counts:HashMap<u8,u8>=HashMap::new();for c in cards{*counts.entry(c.rank).or_insert(0)+=1}let mut groups:Vec<(u8,u8)>=counts.iter().map(|(r,n)|(*n,*r)).collect();groups.sort_by(|a,b|b.cmp(a));let flush=cards.len()==5&&cards.iter().all(|c|c.suit==cards[0].suit);let mut ranks:Vec<u8>=cards.iter().map(|c|c.rank).collect();ranks.sort();ranks.dedup();let straight=cards.len()==5&&ranks.len()==5&&(ranks[4]-ranks[0]==4||ranks==vec![2,3,4,5,14]);
let(n,ch,m)=if straight&&flush{if ranks.contains(&14)&&ranks.contains(&10){("Royal Flush",120.0,10.0)}else{("Straight Flush",100.0,8.0)}}else if groups.first().map(|g|g.0)==Some(4){("Four of a Kind",60.0,7.0)}else if groups.first().map(|g|g.0)==Some(3)&&groups.get(1).map(|g|g.0)==Some(2){("Full House",40.0,4.0)}else if flush{("Flush",35.0,4.0)}else if straight{("Straight",30.0,4.0)}else if groups.first().map(|g|g.0)==Some(3){("Three of a Kind",30.0,3.0)}else if groups.first().map(|g|g.0)==Some(2)&&groups.get(1).map(|g|g.0)==Some(2){("Two Pair",20.0,2.0)}else if groups.first().map(|g|g.0)==Some(2){("Pair",10.0,2.0)}else{("High Card",5.0,1.0)};(n.into(),ch,m)}
fn rgb(h:u32)->Color{Color::from_rgba((h>>16)as u8,(h>>8)as u8,h as u8,255)}
fn rgba(h:u32,a:u8)->Color{Color::from_rgba((h>>16)as u8,(h>>8)as u8,h as u8,a)}

fn glyph(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        'A'=>[14,17,17,31,17,17,17], 'B'=>[30,17,17,30,17,17,30],
        'C'=>[14,17,16,16,16,17,14], 'D'=>[30,17,17,17,17,17,30],
        'E'=>[31,16,16,30,16,16,31], 'F'=>[31,16,16,30,16,16,16],
        'G'=>[14,17,16,23,17,17,15], 'H'=>[17,17,17,31,17,17,17],
        'I'=>[31,4,4,4,4,4,31], 'J'=>[7,2,2,2,18,18,12],
        'K'=>[17,18,20,24,20,18,17], 'L'=>[16,16,16,16,16,16,31],
        'M'=>[17,27,21,21,17,17,17], 'N'=>[17,25,21,19,17,17,17],
        'O'=>[14,17,17,17,17,17,14], 'P'=>[30,17,17,30,16,16,16],
        'Q'=>[14,17,17,17,21,18,13], 'R'=>[30,17,17,30,20,18,17],
        'S'=>[15,16,16,14,1,1,30], 'T'=>[31,4,4,4,4,4,4],
        'U'=>[17,17,17,17,17,17,14], 'V'=>[17,17,17,17,17,10,4],
        'W'=>[17,17,17,21,21,21,10], 'X'=>[17,17,10,4,10,17,17],
        'Y'=>[17,17,10,4,4,4,4], 'Z'=>[31,1,2,4,8,16,31],
        '0'=>[14,17,19,21,25,17,14], '1'=>[4,12,4,4,4,4,14],
        '2'=>[14,17,1,2,4,8,31], '3'=>[30,1,1,14,1,1,30],
        '4'=>[2,6,10,18,31,2,2], '5'=>[31,16,16,30,1,1,30],
        '6'=>[14,16,16,30,17,17,14], '7'=>[31,1,2,4,8,8,8],
        '8'=>[14,17,17,14,17,17,14], '9'=>[14,17,17,15,1,1,14],
        ':'=>[0,4,4,0,4,4,0], ';'=>[0,4,4,0,4,4,8],
        '.'=>[0,0,0,0,0,12,12], ','=>[0,0,0,0,4,4,8],
        '!'=>[4,4,4,4,4,0,4], '?'=>[14,17,1,2,4,0,4],
        '-'=>[0,0,0,31,0,0,0], '/'=>[1,2,2,4,8,8,16],
        '+'=>[0,4,4,31,4,4,0], '
fn rank(r:u8)->&'static str{match r{11=>"J",12=>"Q",13=>"K",14=>"A",2=>"2",3=>"3",4=>"4",5=>"5",6=>"6",7=>"7",8=>"8",9=>"9",10=>"10",_=>"?"}}
fn suit_color(s:u8)->Color{if s<=1{rgb(0xD84E66)}else{rgb(0x263044)}}

fn suit_icon(x:f32,y:f32,z:f32,s:u8,c:Color){match s{0=>{draw_circle(x-z*0.22,y-z*0.10,z*0.25,c);draw_circle(x+z*0.22,y-z*0.10,z*0.25,c);draw_triangle(vec2(x-z*0.46,y),vec2(x+z*0.46,y),vec2(x,y+z*0.60),c)},1=>draw_poly(x,y,4,z*0.48,0.0,c),2=>{draw_circle(x,y-z*0.20,z*0.22,c);draw_circle(x-z*0.22,y+z*0.02,z*0.22,c);draw_circle(x+z*0.22,y+z*0.02,z*0.22,c);draw_triangle(vec2(x-z*0.12,y+z*0.10),vec2(x+z*0.12,y+z*0.10),vec2(x,y+z*0.50),c)},_=>{draw_triangle(vec2(x,y-z*0.52),vec2(x-z*0.48,y+z*0.15),vec2(x+z*0.48,y+z*0.15),c);draw_circle(x-z*0.22,y+z*0.05,z*0.24,c);draw_circle(x+z*0.22,y+z*0.05,z*0.24,c);draw_rectangle(x-z*0.07,y+z*0.22,z*0.14,z*0.30,c)}}}
fn draw_card(c:Card,x:f32,y:f32,w:f32,h:f32,hover:bool,t:f64){let lift=if c.selected{16.0}else if hover{7.0}else{0.0};let yy=y-lift+if c.selected{(t*6.0).sin()as f32*1.3}else{0.0};draw_rectangle(x+4.0,yy+5.0,w,h,rgba(0x080A16,120));draw_rectangle(x,yy,w,h,rgb(0xF4EEDC));draw_rectangle(x+3.0,yy+3.0,w-6.0,h-6.0,rgb(0xFFF8E9));draw_rectangle_lines(x,yy,w,h,3.0,if c.selected{rgb(0xF2C65D)}else{rgb(0xB7B2A7)});let col=suit_color(c.suit);draw_text(rank(c.rank),x+8.0,yy+26.0,22.0,col);pixel_suit(x+8.0,yy+30.0,12.0,c.suit,col);pixel_suit(x+w*0.5-14.0,yy+h*0.5-14.0,28.0,c.suit,col);draw_text(rank(c.rank),x+w-25.0,yy+h-8.0,22.0,col);draw_rectangle(x+5.0,yy+h-4.0,w-10.0,2.0,rgba(0x8B806B,100));if c.selected{draw_rectangle_lines(x-3.0,yy-3.0,w+6.0,h+6.0,3.0,rgb(0xF2C65D));}}
fn draw_joker(j:&Joker,x:f32,y:f32,w:f32,h:f32,sel:bool){draw_rectangle(x+4.0,y+5.0,w,h,rgba(0x080A16,145));draw_rectangle(x,y,w,h,rgb(0x252641));draw_rectangle(x+3.0,y+3.0,w-6.0,h-6.0,rgb(0x343653));draw_rectangle(x+8.0,y+8.0,5.0,h-16.0,j.tint());draw_rectangle_lines(x,y,w,h,if sel{3.0}else{1.5},if sel{rgb(0xF7D477)}else{j.tint()});draw_text("JOKER",x+22.0,y+20.0,12.0,j.tint());draw_text(j.name,x+22.0,y+39.0,15.0,rgb(0xFFF2D9));draw_text(j.desc,x+22.0,y+h-9.0,10.5,rgb(0xBFC4D8));}
fn background(t:f64){clear_background(rgb(0x17172B));for y in(0..720).step_by(32){for x in(0..1280).step_by(32){let n=(x*13+y*7)%17;draw_rectangle(x as f32,y as f32,30.0,30.0,if n<3{rgba(0x454064,34)}else{rgba(0x2A2B49,24)});}}for i in 0..12{let bx=1000.0+(i%4)as f32*22.0;let by=118.0+(i/4)as f32*22.0;draw_rectangle(bx,by,12.0,12.0,rgba(0xD86B86,20));}for i in 0..10{let bx=170.0+(i%5)as f32*20.0;let by=590.0+(i/5)as f32*20.0;draw_rectangle(bx,by,10.0,10.0,rgba(0x62D5B9,18));}for i in 0..9{let y=112.0+i as f32*67.0;draw_line(0.0,y,W,y-80.0,1.0,rgba(0x7C719B,16));}let p=((t*1.4).sin()as f32+1.0)*0.5;draw_rectangle(0.0,0.0,W,7.0,rgb(0xE66B83));draw_rectangle(0.0,H-7.0,W,7.0,rgb(0x64D6B6));draw_rectangle(0.0,7.0,W,2.0,rgba(0xE66B83,(35.0+p*35.0)as u8));}

fn draw_jester(x: f32, y: f32, scale: f32) {
    let dark=rgb(0x17172B); let cream=rgb(0xF6E8C8); let gold=rgb(0xF4C96D);
    let red=rgb(0xD7657E); let teal=rgb(0x65D6B7); let violet=rgb(0x8D70C5);
    draw_rectangle(x+5.0*scale,y+7.0*scale,18.0*scale,20.0*scale,rgba(0x050612,120));
    for py in 0..18 {
        for px in 0..16 {
            let mut color: Option<Color> = None;
            // Two-point jester cap with a gold bell on each end.
            if py==0 && (px==4||px==5||px==10||px==11) { color=Some(gold); }
            if py==1 && ((3..=6).contains(&px)||(9..=12).contains(&px)) { color=Some(if px<8{red}else{teal}); }
            if py==2 && (2..=13).contains(&px) { color=Some(if px==2||px==13{dark}else if px<8{red}else{teal}); }
            if py==3 && (1..=14).contains(&px) { color=Some(if px==1||px==14{dark}else if px<8{red}else{teal}); }
            // Framed face.
            if (4..=10).contains(&py) && (3..=12).contains(&px) {
                color=Some(if px==3||px==12||py==4||py==10{dark}else{cream});
            }
            if py==6 && (px==6||px==9) { color=Some(dark); }
            if py==8 && (px==5||px==10) { color=Some(red); }
            if py==9 && (7..=8).contains(&px) { color=Some(dark); }
            // Collar and coat.
            if py==11 && (4..=11).contains(&px) { color=Some(gold); }
            if (12..=17).contains(&py) && (2..=13).contains(&px) {
                color=Some(if px==2||px==13{dark}else{violet});
            }
            if py>=13 && py<=16 && (px==5||px==10) { color=Some(if px==5{red}else{teal}); }
            if py==14 && (7..=8).contains(&px) { color=Some(gold); }
            if py==17 && (4..=11).contains(&px) { color=Some(dark); }
            if let Some(col)=color {
                draw_rectangle(x+px as f32*scale,y+py as f32*scale,scale,scale,col);
            }
        }
    }
    draw_rectangle(x+0.0*scale,y+8.0*scale,scale,scale,gold);
    draw_rectangle(x+15.0*scale,y+8.0*scale,scale,scale,gold);
}
fn draw_chip(x:f32,y:f32,s:f32,color:Color){
    draw_rectangle(x+3.0*s,y+4.0*s,18.0*s,18.0*s,rgba(0x050612,130));
    draw_rectangle(x+2.0*s,y+2.0*s,18.0*s,18.0*s,color);
    draw_rectangle(x+5.0*s,y+5.0*s,12.0*s,12.0*s,rgb(0xF2E9D7));
    draw_rectangle(x+8.0*s,y+8.0*s,6.0*s,6.0*s,color);
    draw_rectangle(x+9.0*s,y+0.0*s,4.0*s,2.0*s,rgb(0xFFF0B5));
    draw_rectangle(x+9.0*s,y+20.0*s,4.0*s,2.0*s,rgb(0xFFF0B5));
    draw_rectangle(x+0.0*s,y+9.0*s,2.0*s,4.0*s,rgb(0xFFF0B5));
    draw_rectangle(x+20.0*s,y+9.0*s,2.0*s,4.0*s,rgb(0xFFF0B5));
}

fn logo(x:f32,y:f32,s:f32){draw_text("MISDEAL",x+5.0,y+5.0,62.0*s,rgb(0x080A16));draw_text("MISDEAL",x,y,62.0*s,rgb(0xF5D17B));draw_rectangle(x+1.0,y+8.0,4.0,34.0*s,rgb(0xE46D87));draw_text("THE HOUSE ALWAYS DEALS",x+2.0,y+24.0+47.0*s,13.0*s,rgb(0x8DE3CB));}
fn hit(mx:f32,my:f32,x:f32,y:f32,w:f32,h:f32)->bool{mx>=x&&mx<=x+w&&my>=y&&my<=y+h}
fn button(label:&str,x:f32,y:f32,w:f32,h:f32,mx:f32,my:f32,enabled:bool)->bool{hit(mx,my,x,y,w,h)&&is_mouse_button_pressed(MouseButton::Left)&&enabled}
fn draw_button(label:&str,x:f32,y:f32,w:f32,h:f32,mx:f32,my:f32,enabled:bool){let hov=hit(mx,my,x,y,w,h);let fill=if !enabled{rgb(0x34354B)}else if hov{rgb(0xF0C86E)}else{rgb(0xD77B72)};draw_rectangle(x+3.0,y+4.0,w,h,rgba(0x050612,160));draw_rectangle(x,y,w,h,fill);draw_rectangle_lines(x,y,w,h,2.0,if hov&&enabled{rgb(0xFFF0B5)}else{rgb(0xF6BCA0)});let tc=if !enabled{rgb(0x85869A)}else if hov{rgb(0x2A2430)}else{rgb(0xFFF4E5)};let sz=if label.len()>18{14.0}else{17.0};let tw=label.chars().count() as f32*sz*0.5;draw_text(label,x+(w-tw)*0.5,y+h*0.5+sz*0.34,sz,tc);}
fn panel(x:f32,y:f32,w:f32,h:f32,title:&str){draw_rectangle(x+5.0,y+6.0,w,h,rgba(0x060816,150));draw_rectangle(x,y,w,h,rgb(0x252640));draw_rectangle(x+4.0,y+4.0,w-8.0,h-8.0,rgb(0x1D2038));draw_rectangle(x,y,w,4.0,rgb(0x6DD1B7));draw_text(title,x+16.0,y+28.0,16.0,rgb(0xF0D183));}
fn hud(g:&Game){draw_rectangle(0.0,8.0,W,76.0,rgb(0x20213B));logo(28.0,40.0,0.48);draw_text(&format!("ANTE {:02}",g.ante),355.0,39.0,19.0,rgb(0xF4D17B));draw_text(g.blind_name(),355.0,62.0,13.0,rgb(0xB4B9D2));draw_rectangle(540.0,22.0,2.0,48.0,rgba(0xA8A9C2,70));draw_text("CASH",566.0,37.0,12.0,rgb(0xB4B9D2));draw_text(&format!("CASH {}",g.money),566.0,65.0,25.0,rgb(0x8DE0BC));draw_text("CARDS",705.0,37.0,12.0,rgb(0xB4B9D2));draw_text(&format!("{}",g.deck.len()+g.discard.len()),705.0,65.0,25.0,rgb(0xF3D27F));draw_text("JOKERS",815.0,37.0,12.0,rgb(0xB4B9D2));draw_text(&format!("{}/5",g.jokers.len()),815.0,65.0,25.0,rgb(0xF3D27F));draw_rectangle(1010.0,24.0,230.0,44.0,rgb(0x292A45));draw_text(&format!("RUN WINS  {}",g.run_wins),1030.0,51.0,14.0,rgb(0x8DE0BC));}
fn draw_play(g:&Game,mx:f32,my:f32,t:f64){hud(g);panel(32.0,108.0,242.0,530.0,"CURRENT BLIND");draw_text(&format!("ANTE {}",g.ante),50.0,165.0,24.0,rgb(0xF0D183));draw_text(g.blind_name(),50.0,190.0,16.0,rgb(0xF4F0E6));if g.blind==2{draw_text(g.boss_name(),50.0,221.0,15.0,rgb(0xE77C91));draw_text(g.boss_rule(),50.0,244.0,12.0,rgb(0xC1C6DA));}else{draw_text(if g.blind==0{"A warm-up hand."}else{"The stakes rise."},50.0,223.0,13.0,rgb(0xBFC4D8));}draw_rectangle(49.0,270.0,206.0,2.0,rgba(0xABB4CF,75));draw_text("SCORE",50.0,301.0,13.0,rgb(0xBFC4D8));draw_text(&format!("{}",g.score),50.0,339.0,32.0,rgb(0xF4D17B));draw_text(&format!("TARGET  {}",g.target),50.0,366.0,14.0,rgb(0x8DE0BC));let ratio=(g.score as f32/g.target.max(1)as f32).min(1.0);draw_rectangle(50.0,381.0,204.0,12.0,rgb(0x101326));draw_rectangle(50.0,381.0,204.0*ratio,12.0,rgb(0x68D2B5));draw_rectangle_lines(50.0,381.0,204.0,12.0,1.0,rgb(0x7A819B));draw_text("HANDS LEFT",50.0,431.0,13.0,rgb(0xBFC4D8));draw_text(&format!("{}",g.hands),207.0,432.0,22.0,rgb(0xF4D17B));draw_text("DISCARDS",50.0,468.0,13.0,rgb(0xBFC4D8));draw_text(&format!("{}",g.discards),207.0,469.0,22.0,rgb(0xF4D17B));draw_text("LAST HAND",50.0,520.0,12.0,rgb(0xBFC4D8));draw_text(&g.last_hand,50.0,544.0,16.0,rgb(0xF3D17C));draw_text(&format!("+{}",g.last_gain),50.0,570.0,18.0,rgb(0x8DE0BC));draw_text("SPACE PLAY / BKSP DISCARD",50.0,610.0,10.0,rgb(0xAEB4C7));panel(292.0,108.0,956.0,285.0,"THE FELT");draw_rectangle(313.0,145.0,914.0,225.0,rgb(0x254C4A));draw_rectangle(320.0,152.0,900.0,211.0,rgb(0x285956));for i in 0..18{let x=340.0+i as f32*50.0;draw_line(x,160.0,x-40.0,355.0,1.0,rgba(0xBDE0B6,13));}draw_circle(770.0,257.0,91.0,rgba(0xD0B879,16));draw_circle_lines(770.0,257.0,91.0,2.0,rgba(0xD9C78D,45));draw_text("MISDEAL",713.0,250.0,25.0,rgba(0xE6D59F,100));draw_chip(1178.0,302.0,1.2,rgb(0xD7657E));draw_chip(1138.0,314.0,1.2,rgb(0x65D6B7));draw_text(&format!("{}  //  {}  //  {} HANDS",g.rival.name,g.rival.score,g.rival.hands),350.0,181.0,14.0,rgb(0xF2D17A));let rival_ratio=(g.rival.score as f32/g.target.max(1)as f32).min(1.0);draw_rectangle(355.0,195.0,850.0,5.0,rgb(0x15172B));draw_rectangle(355.0,195.0,850.0*rival_ratio,5.0,rgb(0xE16C86));for i in 0..g.rival.hand.len(){draw_card_back(525.0+i as f32*68.0,212.0,54.0,76.0,(t*1.2).sin()as f32*0.5+0.5);}draw_text(&format!("BOT PLAY: {}  +{}",g.rival.last_hand,g.rival.last_gain),350.0,341.0,13.0,rgb(0xE8DDAF));draw_text("YOUR JOKER RACK",312.0,420.0,12.0,rgb(0xB9C0D6));if g.jokers.is_empty(){draw_text("No jokers yet. Clear this blind to visit the shop.",485.0,452.0,14.0,rgb(0xA4ADC5));}else{for(i,j)in g.jokers.iter().enumerate(){draw_joker(j,312.0+i as f32*180.0,430.0,166.0,58.0,false);}}draw_text("YOUR HAND",312.0,510.0,12.0,rgb(0xB9C0D6));let n=g.hand.len().max(1);let step=if n>7{98.0}else{106.0};let start=312.0+(914.0-(n as f32-1.0)*step-90.0)*0.5;for(i,c)in g.hand.iter().enumerate(){let x=start+i as f32*step;draw_card(*c,x,520.0,90.0,126.0,hit(mx,my,x,520.0-if c.selected{16.0}else{0.0},90.0,126.0),t);}draw_text("SELECT UP TO FIVE CARDS",315.0,675.0,11.0,rgb(0xAEB4C7));}
fn draw_shop(g:&Game){hud(g);panel(32.0,112.0,1216.0,520.0,"THE AFTER-HOURS SHOP");draw_text("SPEND YOUR CASH. BUILD A STRANGE LITTLE ENGINE.",64.0,167.0,16.0,rgb(0x8DE0BC));draw_text("JOKERS",95.0,218.0,15.0,rgb(0xF0D183));draw_text("Each Joker permanently changes your scoring for this run.",95.0,240.0,13.0,rgb(0xBFC4D8));for i in 0..2{let x=100.0+i as f32*340.0;let y=270.0;if let Some(j)=g.offers.get(i){draw_rectangle(x+5.0,y+7.0,270.0,215.0,rgba(0x050612,170));draw_rectangle(x,y,270.0,215.0,rgb(0x292A48));draw_rectangle(x+8.0,y+8.0,254.0,199.0,rgb(0x373854));draw_rectangle(x+8.0,y+8.0,254.0,7.0,j.tint());draw_text("JOKER",x+25.0,y+52.0,15.0,j.tint());draw_text(j.name,x+25.0,y+92.0,21.0,rgb(0xFFF1D6));draw_text(j.desc,x+25.0,y+126.0,14.0,rgb(0xBEC4D9));draw_text(&format!("COST {}",j.cost),x+25.0,y+168.0,18.0,rgb(0x8DE0BC));draw_text(if g.bought[i]{"PURCHASED"}else{"CLICK TO BUY"},x+25.0,y+198.0,12.0,if g.bought[i]{rgb(0x8DE0BC)}else{rgb(0xE3DAB8)});}}draw_text("YOUR JOKERS",820.0,218.0,15.0,rgb(0xF0D183));if g.jokers.is_empty(){draw_text("Your rack is empty.",820.0,252.0,14.0,rgb(0xBFC4D8));}else{for(i,j)in g.jokers.iter().enumerate(){draw_joker(j,820.0,270.0+i as f32*65.0,350.0,54.0,g.selected_joker==Some(i));}}draw_text(&g.message,100.0,565.0,14.0,rgb(0xE9D9A6));draw_text("SELL A SELECTED JOKER FOR $3. MAXIMUM RACK SIZE: 5.",100.0,596.0,11.0,rgb(0xAEB4C7));}
fn draw_menu(t:f64){logo(390.0,225.0,1.45);draw_text("A POKER ROGUELIKE ABOUT ONE MORE HAND.",390.0,375.0,18.0,rgb(0xD1D2E0));draw_text("BUILD YOUR DECK. BREAK THE ODDS. OUTPLAY THE HOUSE.",390.0,404.0,12.0,rgb(0x8EDCC4));draw_card(Card{rank:14,suit:0,selected:false},220.0,250.0,110.0,155.0,false,t);draw_card(Card{rank:7,suit:3,selected:false},285.0,270.0,110.0,155.0,false,t);draw_card(Card{rank:10,suit:1,selected:false},350.0,245.0,110.0,155.0,false,t);draw_jester(1000.0,225.0+((t*2.0).sin()as f32*5.0),8.0);draw_chip(920.0,430.0,2.0,rgb(0xD7657E));draw_chip(966.0,450.0,2.0,rgb(0x65D6B7));draw_chip(1012.0,430.0,2.0,rgb(0xF4C96D));draw_text("PIXEL POKER / OFFLINE / ONE PLAYER VS THE HOUSEBOT",390.0,450.0,12.0,rgb(0xAEB4C7));}
fn draw_help(){panel(110.0,105.0,1060.0,545.0,"HOW TO PLAY MISDEAL");let rows=[("01  BUILD A HAND","Select up to five cards from your eight-card hand. Make pairs, flushes, straights and more."),("02  SCORE THE BLIND","Each blind has a target. Your hand's chips are multiplied by its Mult and Joker bonuses."),("03  MANAGE YOUR TURNS","You begin with four hands and three discards. Run out of hands before the target and the run ends."),("04  SHOP BETWEEN BLINDS","Clear a blind to earn cash. Buy Jokers, reroll the shelf, or sell a Joker for $3."),("05  SURVIVE THE ANTES","Every Ante has a Small Blind, Big Blind, and Boss Blind. Beat all eight to win."),("BOSS BLINDS","Every boss bends the rules. Read its effect in the left panel before playing."),("CONTROLS","Mouse select. 1-8 toggle. SPACE / ENTER play. BACKSPACE discard. R sorts. ESC pauses.")];let mut y=180.0;for(a,b)in rows{draw_text(a,155.0,y,17.0,rgb(0xF0D183));draw_text(b,155.0,y+25.0,13.0,rgb(0xC5CADB));y+=62.0;}}
fn draw_settings(g:&Game){panel(250.0,150.0,780.0,410.0,"SETTINGS");draw_text("SCREEN SHAKE",325.0,265.0,18.0,rgb(0xF0D183));draw_text(if g.shake{"ON"}else{"OFF"},835.0,265.0,18.0,rgb(0x8DE0BC));draw_text("CRT SCANLINES",325.0,345.0,18.0,rgb(0xF0D183));draw_text(if g.scanlines{"ON"}else{"OFF"},835.0,345.0,18.0,rgb(0x8DE0BC));draw_text("All visuals are generated locally. No external downloads or accounts.",325.0,425.0,13.0,rgb(0xBFC4D8));}
fn draw_end(title:&str,sub:&str,score:u64,ante:u8){draw_text(title,315.0,270.0,58.0,rgb(0xF4D17B));draw_text(sub,320.0,320.0,19.0,rgb(0xD6D8E4));draw_text(&format!("FINAL ANTE {}     BEST HAND SCORE {}",ante.min(MAX_ANTE),score),320.0,375.0,17.0,rgb(0x8DE0BC));draw_text("THE HOUSE WILL DEAL AGAIN.",320.0,425.0,13.0,rgb(0xBFC4D8));}
fn mouse_virtual()->(f32,f32,f32){let s=(screen_width()/W).min(screen_height()/H);let ox=(screen_width()-W*s)*0.5;let oy=(screen_height()-H*s)*0.5;let(mx,my)=mouse_position();((mx-ox)/s,(my-oy)/s,s)}
fn conf()->Conf{Conf{window_title:"MISDEAL - The House Always Deals".into(),window_width:1280,window_height:720,window_resizable:true,high_dpi:true,sample_count:1,..Default::default()}}
#[macroquad::main(conf)]async fn main(){let mut g=Game::new();loop{let t=get_time();let(mx,my,s)=mouse_virtual();let ox=(screen_width()-W*s)*0.5;let oy=(screen_height()-H*s)*0.5;set_camera(&Camera2D{target:vec2(W*0.5,H*0.5),zoom:vec2(2.0/W,2.0/H),viewport:Some((ox as i32,oy as i32,(W*s)as i32,(H*s)as i32)),..Default::default()});
match g.screen{
Screen::Menu=>{if button("START RUN",390.0,500.0,220.0,56.0,mx,my,true){g.start()}if button("HOW TO PLAY",630.0,500.0,180.0,56.0,mx,my,true){g.screen=Screen::Help}if button("SETTINGS",830.0,500.0,150.0,56.0,mx,my,true){g.screen=Screen::Settings}},
Screen::Playing=>{if is_key_pressed(KeyCode::Escape){g.screen=Screen::Paused}for i in 0..8{let k=match i{0=>KeyCode::Key1,1=>KeyCode::Key2,2=>KeyCode::Key3,3=>KeyCode::Key4,4=>KeyCode::Key5,5=>KeyCode::Key6,6=>KeyCode::Key7,_=>KeyCode::Key8};if is_key_pressed(k){g.toggle(i)}}if is_key_pressed(KeyCode::Space)||is_key_pressed(KeyCode::Enter){g.play()}if is_key_pressed(KeyCode::Backspace){g.discard_selected()}if is_key_pressed(KeyCode::R){g.sort()}let n=g.hand.len().max(1);let step=if n>7{98.0}else{106.0};let start=312.0+(914.0-(n as f32-1.0)*step-90.0)*0.5;for i in 0..g.hand.len(){let x=start+i as f32*step;if hit(mx,my,x,500.0,90.0,146.0)&&is_mouse_button_pressed(MouseButton::Left){g.toggle(i)}}if button("PLAY HAND",850.0,650.0,150.0,48.0,mx,my,g.selected()>0){g.play()}if button("DISCARD",1015.0,650.0,120.0,48.0,mx,my,g.selected()>0&&g.discards>0&&!(g.blind==2&&g.boss_id()==4)){g.discard_selected()}if button("SORT",1150.0,650.0,90.0,48.0,mx,my,true){g.sort()}},
Screen::Shop=>{for i in 0..2{let x=100.0+i as f32*340.0;if hit(mx,my,x,270.0,270.0,215.0)&&is_mouse_button_pressed(MouseButton::Left){g.buy(i)}}for i in 0..g.jokers.len(){let y=270.0+i as f32*65.0;if hit(mx,my,820.0,y,350.0,54.0)&&is_mouse_button_pressed(MouseButton::Left){g.selected_joker=if g.selected_joker==Some(i){None}else{Some(i)}}}if button("REROLL $5",100.0,650.0,150.0,48.0,mx,my,g.money>=5){g.reroll()}if button("SELL SELECTED $3",270.0,650.0,200.0,48.0,mx,my,g.selected_joker.is_some()){g.sell()}if button("CONTINUE",1010.0,650.0,220.0,48.0,mx,my,true){g.leave_shop()}if is_key_pressed(KeyCode::Escape){g.leave_shop()}},
Screen::Help=>{if button("BACK",1000.0,650.0,150.0,48.0,mx,my,true){g.screen=Screen::Menu}},
Screen::Settings=>{if button("TOGGLE SHAKE",325.0,460.0,190.0,48.0,mx,my,true){g.shake=!g.shake}if button("TOGGLE SCANLINES",540.0,460.0,210.0,48.0,mx,my,true){g.scanlines=!g.scanlines}if button("BACK",900.0,620.0,150.0,48.0,mx,my,true){g.screen=Screen::Menu}},
Screen::Paused=>{if button("RESUME",430.0,430.0,180.0,54.0,mx,my,true){g.screen=Screen::Playing}if button("HOW TO PLAY",630.0,430.0,180.0,54.0,mx,my,true){g.screen=Screen::Help}if button("QUIT TO TITLE",830.0,430.0,190.0,54.0,mx,my,true){g.screen=Screen::Menu}if is_key_pressed(KeyCode::Escape){g.screen=Screen::Playing}},
Screen::GameOver|Screen::RivalWon|Screen::Victory=>{if button("PLAY AGAIN",480.0,500.0,190.0,54.0,mx,my,true){g.start()}if button("MAIN MENU",695.0,500.0,170.0,54.0,mx,my,true){g.screen=Screen::Menu}}
}
background(t);match g.screen{Screen::Menu=>draw_menu(t),Screen::Playing=>draw_play(&g,mx,my,t),Screen::Shop=>draw_shop(&g),Screen::Help=>draw_help(),Screen::Settings=>draw_settings(&g),Screen::Paused=>{draw_play(&g,mx,my,t);draw_rectangle(0.0,0.0,W,H,rgba(0x090A18,190));draw_text("RUN PAUSED",475.0,330.0,44.0,rgb(0xF4D17B));draw_text("The table will wait.",520.0,370.0,15.0,rgb(0xD5D7E4));},Screen::GameOver=>draw_end("BUSTED.","The house kept its table. You ran out of hands.",g.score,g.ante),Screen::RivalWon=>draw_end("OUTPLAYED.","The Housebot reached the target before you.",g.score,g.ante),Screen::Victory=>draw_end("HOUSE BROKEN!","Eight Antes cleared. You own the table now.",g.score,MAX_ANTE)}
match g.screen{
Screen::Menu=>{draw_button("START RUN",390.0,500.0,220.0,56.0,mx,my,true);draw_button("HOW TO PLAY",630.0,500.0,180.0,56.0,mx,my,true);draw_button("SETTINGS",830.0,500.0,150.0,56.0,mx,my,true);},
Screen::Playing=>{draw_button("PLAY HAND",850.0,650.0,150.0,48.0,mx,my,g.selected()>0);draw_button("DISCARD",1015.0,650.0,120.0,48.0,mx,my,g.selected()>0&&g.discards>0&&!(g.blind==2&&g.boss_id()==4));draw_button("SORT",1150.0,650.0,90.0,48.0,mx,my,true);},
Screen::Shop=>{draw_button("REROLL $5",100.0,650.0,150.0,48.0,mx,my,g.money>=5);draw_button("SELL SELECTED $3",270.0,650.0,200.0,48.0,mx,my,g.selected_joker.is_some());draw_button("CONTINUE",1010.0,650.0,220.0,48.0,mx,my,true);},
Screen::Help=>draw_button("BACK",1000.0,650.0,150.0,48.0,mx,my,true),
Screen::Settings=>{draw_button("TOGGLE SHAKE",325.0,460.0,190.0,48.0,mx,my,true);draw_button("TOGGLE SCANLINES",540.0,460.0,210.0,48.0,mx,my,true);draw_button("BACK",900.0,620.0,150.0,48.0,mx,my,true);},
Screen::Paused=>{draw_button("RESUME",430.0,430.0,180.0,54.0,mx,my,true);draw_button("HOW TO PLAY",630.0,430.0,180.0,54.0,mx,my,true);draw_button("QUIT TO TITLE",830.0,430.0,190.0,54.0,mx,my,true);},
Screen::GameOver|Screen::RivalWon|Screen::Victory=>{draw_button("PLAY AGAIN",480.0,500.0,190.0,54.0,mx,my,true);draw_button("MAIN MENU",695.0,500.0,170.0,54.0,mx,my,true);}
}
if g.scanlines{for y in(0..720).step_by(4){draw_rectangle(0.0,y as f32,W,1.0,rgba(0x05040D,36));}}set_default_camera();next_frame().await;
}}=>[14,21,20,14,5,21,14],
        '#'=>[10,31,10,10,31,10,0], '\''=>[4,4,8,0,0,0,0],
        '"'=>[10,10,0,0,0,0,0], '('=>[2,4,8,8,8,4,2],
        ')'=>[8,4,2,2,2,4,8], '='=>[0,31,0,31,0,0,0],
        '*'=>[0,21,14,31,14,21,0], '_'=>[0,0,0,0,0,0,31],
        '['=>[14,8,8,8,8,8,14], ']'=>[14,2,2,2,2,2,14],
        ' '=>[0;7], _=>[31,17,1,2,4,0,4],
    }
}
fn draw_text(text: &str, x: f32, y: f32, font_size: f32, color: Color) {
    let scale = (font_size / 12.0).max(0.75);
    let mut pen_x = x;
    let top = y - 7.0 * scale;
    for ch in text.chars() {
        let rows = glyph(ch);
        for (row_index, row) in rows.iter().enumerate() {
            for col in 0..5 {
                if row & (1 << (4-col)) != 0 {
                    draw_rectangle(pen_x + col as f32 * scale, top + row_index as f32 * scale, scale, scale, color);
                }
            }
        }
        pen_x += 6.0 * scale;
    }
}
fn pixel_suit(x: f32, y: f32, size: f32, suit: u8, color: Color) {
    let art: [u8;5] = match suit {
        0 => [10,31,31,14,4],      // heart
        1 => [4,14,31,14,4],       // diamond
        2 => [4,14,31,4,14],       // club
        _ => [4,14,31,14,4],       // spade silhouette
    };
    let px = size / 5.0;
    for (ry,row) in art.iter().enumerate() {
        for cx in 0..5 {
            if row & (1 << (4-cx)) != 0 {
                draw_rectangle(x + cx as f32 * px, y + ry as f32 * px, px, px, color);
            }
        }
    }
}
fn draw_card_back(x: f32, y: f32, w: f32, h: f32, pulse: f32) {
    draw_rectangle(x+3.0,y+4.0,w,h,rgba(0x070916,150));
    draw_rectangle(x,y,w,h,rgb(0xE1B96D));
    draw_rectangle(x+3.0,y+3.0,w-6.0,h-6.0,rgb(0x24213F));
    draw_rectangle(x+7.0,y+7.0,w-14.0,h-14.0,rgb(0xB95E79));
    draw_rectangle(x+10.0,y+10.0,w-20.0,h-20.0,rgb(0x322A53));
    let tile = 6.0;
    let mut row = 0;
    let mut yy = y + 12.0;
    while yy < y+h-12.0 {
        let mut xx = x + 12.0;
        let mut col = 0;
        while xx < x+w-12.0 {
            if (row+col)%2==0 { draw_rectangle(xx,yy,tile.min(x+w-12.0-xx),tile.min(y+h-12.0-yy),rgba(0xE5C577,55)); }
            xx += tile; col += 1;
        }
        yy += tile; row += 1;
    }
    let center = rgb(0xF4D27C);
    let cx=x+w*0.5; let cy=y+h*0.5;
    draw_rectangle(cx-2.0,cy-12.0,4.0,24.0,center);
    draw_rectangle(cx-8.0,cy-6.0,16.0,12.0,center);
    draw_rectangle(cx-4.0,cy-4.0,8.0,8.0,rgb(0xB95E79));
    draw_rectangle_lines(x,y,w,h,2.0,rgba(0xFFF0BB,(170.0+pulse*70.0)as u8));
}

fn rank(r:u8)->&'static str{match r{11=>"J",12=>"Q",13=>"K",14=>"A",2=>"2",3=>"3",4=>"4",5=>"5",6=>"6",7=>"7",8=>"8",9=>"9",10=>"10",_=>"?"}}
fn suit_color(s:u8)->Color{if s<=1{rgb(0xD84E66)}else{rgb(0x263044)}}
fn suit_icon(x:f32,y:f32,z:f32,s:u8,c:Color){match s{0=>{draw_circle(x-z*0.22,y-z*0.10,z*0.25,c);draw_circle(x+z*0.22,y-z*0.10,z*0.25,c);draw_triangle(vec2(x-z*0.46,y),vec2(x+z*0.46,y),vec2(x,y+z*0.60),c)},1=>draw_poly(x,y,4,z*0.48,0.0,c),2=>{draw_circle(x,y-z*0.20,z*0.22,c);draw_circle(x-z*0.22,y+z*0.02,z*0.22,c);draw_circle(x+z*0.22,y+z*0.02,z*0.22,c);draw_triangle(vec2(x-z*0.12,y+z*0.10),vec2(x+z*0.12,y+z*0.10),vec2(x,y+z*0.50),c)},_=>{draw_triangle(vec2(x,y-z*0.52),vec2(x-z*0.48,y+z*0.15),vec2(x+z*0.48,y+z*0.15),c);draw_circle(x-z*0.22,y+z*0.05,z*0.24,c);draw_circle(x+z*0.22,y+z*0.05,z*0.24,c);draw_rectangle(x-z*0.07,y+z*0.22,z*0.14,z*0.30,c)}}}
fn draw_card(c:Card,x:f32,y:f32,w:f32,h:f32,hover:bool,t:f64){let lift=if c.selected{16.0}else if hover{7.0}else{0.0};let yy=y-lift+if c.selected{(t*6.0).sin()as f32*1.3}else{0.0};draw_rectangle(x+4.0,yy+5.0,w,h,rgba(0x080A16,120));draw_rectangle(x,yy,w,h,rgb(0xF4EEDC));draw_rectangle_lines(x,yy,w,h,2.0,if c.selected{rgb(0xF2C65D)}else{rgb(0xB7B2A7)});let col=suit_color(c.suit);draw_text(rank(c.rank),x+8.0,yy+25.0,24.0,col);suit_icon(x+20.0,yy+38.0,12.0,c.suit,col);suit_icon(x+w*0.52,yy+h*0.57,28.0,c.suit,col);draw_text(rank(c.rank),x+w-25.0,yy+h-8.0,24.0,col);if c.selected{draw_rectangle_lines(x-3.0,yy-3.0,w+6.0,h+6.0,2.0,rgb(0xF2C65D));}}
fn draw_joker(j:&Joker,x:f32,y:f32,w:f32,h:f32,sel:bool){draw_rectangle(x+4.0,y+5.0,w,h,rgba(0x080A16,145));draw_rectangle(x,y,w,h,rgb(0x252641));draw_rectangle(x+3.0,y+3.0,w-6.0,h-6.0,rgb(0x343653));draw_rectangle(x+8.0,y+8.0,5.0,h-16.0,j.tint());draw_rectangle_lines(x,y,w,h,if sel{3.0}else{1.5},if sel{rgb(0xF7D477)}else{j.tint()});draw_text("JOKER",x+22.0,y+20.0,12.0,j.tint());draw_text(j.name,x+22.0,y+39.0,15.0,rgb(0xFFF2D9));draw_text(j.desc,x+22.0,y+h-9.0,10.5,rgb(0xBFC4D8));}
fn background(t:f64){clear_background(rgb(0x17172B));for y in(0..720).step_by(32){for x in(0..1280).step_by(32){let n=(x*13+y*7)%17;draw_rectangle(x as f32,y as f32,30.0,30.0,if n<3{rgba(0x454064,34)}else{rgba(0x2A2B49,24)});}}draw_circle(1080.0,145.0,240.0,rgba(0x8D4B79,17));draw_circle(210.0,625.0,300.0,rgba(0x3E9B9A,15));for i in 0..9{let y=112.0+i as f32*67.0;draw_line(0.0,y,W,y-80.0,1.0,rgba(0x7C719B,16));}let p=((t*1.4).sin()as f32+1.0)*0.5;draw_rectangle(0.0,0.0,W,7.0,rgb(0xE66B83));draw_rectangle(0.0,H-7.0,W,7.0,rgb(0x64D6B6));draw_rectangle(0.0,7.0,W,2.0,rgba(0xE66B83,(35.0+p*35.0)as u8));}
fn logo(x:f32,y:f32,s:f32){draw_text("MISDEAL",x+5.0,y+5.0,62.0*s,rgb(0x080A16));draw_text("MISDEAL",x,y,62.0*s,rgb(0xF5D17B));draw_rectangle(x+1.0,y+8.0,4.0,34.0*s,rgb(0xE46D87));draw_text("THE HOUSE ALWAYS DEALS",x+2.0,y+24.0+47.0*s,13.0*s,rgb(0x8DE3CB));}
fn hit(mx:f32,my:f32,x:f32,y:f32,w:f32,h:f32)->bool{mx>=x&&mx<=x+w&&my>=y&&my<=y+h}
fn button(label:&str,x:f32,y:f32,w:f32,h:f32,mx:f32,my:f32,enabled:bool)->bool{hit(mx,my,x,y,w,h)&&is_mouse_button_pressed(MouseButton::Left)&&enabled}
fn draw_button(label:&str,x:f32,y:f32,w:f32,h:f32,mx:f32,my:f32,enabled:bool){let hov=hit(mx,my,x,y,w,h);let fill=if !enabled{rgb(0x34354B)}else if hov{rgb(0xF0C86E)}else{rgb(0xD77B72)};draw_rectangle(x+3.0,y+4.0,w,h,rgba(0x050612,160));draw_rectangle(x,y,w,h,fill);draw_rectangle_lines(x,y,w,h,2.0,if hov&&enabled{rgb(0xFFF0B5)}else{rgb(0xF6BCA0)});let tc=if !enabled{rgb(0x85869A)}else if hov{rgb(0x2A2430)}else{rgb(0xFFF4E5)};let sz=if label.len()>18{14.0}else{17.0};let tw=measure_text(label,None,sz as u16,1.0).width;draw_text(label,x+(w-tw)*0.5,y+h*0.5+sz*0.34,sz,tc);}
fn panel(x:f32,y:f32,w:f32,h:f32,title:&str){draw_rectangle(x+5.0,y+6.0,w,h,rgba(0x060816,150));draw_rectangle(x,y,w,h,rgb(0x252640));draw_rectangle(x+4.0,y+4.0,w-8.0,h-8.0,rgb(0x1D2038));draw_rectangle(x,y,w,4.0,rgb(0x6DD1B7));draw_text(title,x+16.0,y+28.0,16.0,rgb(0xF0D183));}
fn hud(g:&Game){draw_rectangle(0.0,8.0,W,76.0,rgb(0x20213B));logo(28.0,40.0,0.48);draw_text(&format!("ANTE {:02}",g.ante),355.0,39.0,19.0,rgb(0xF4D17B));draw_text(g.blind_name(),355.0,62.0,13.0,rgb(0xB4B9D2));draw_rectangle(540.0,22.0,2.0,48.0,rgba(0xA8A9C2,70));draw_text("CASH",566.0,37.0,12.0,rgb(0xB4B9D2));draw_text(&format!("CASH {}",g.money),566.0,65.0,25.0,rgb(0x8DE0BC));draw_text("CARDS",705.0,37.0,12.0,rgb(0xB4B9D2));draw_text(&format!("{}",g.deck.len()+g.discard.len()),705.0,65.0,25.0,rgb(0xF3D27F));draw_text("JOKERS",815.0,37.0,12.0,rgb(0xB4B9D2));draw_text(&format!("{}/5",g.jokers.len()),815.0,65.0,25.0,rgb(0xF3D27F));draw_rectangle(1010.0,24.0,230.0,44.0,rgb(0x292A45));draw_text(&format!("RUN WINS  {}",g.run_wins),1030.0,51.0,14.0,rgb(0x8DE0BC));}
fn draw_play(g:&Game,mx:f32,my:f32,t:f64){hud(g);panel(32.0,108.0,242.0,530.0,"CURRENT BLIND");draw_text(&format!("ANTE {}",g.ante),50.0,165.0,24.0,rgb(0xF0D183));draw_text(g.blind_name(),50.0,190.0,16.0,rgb(0xF4F0E6));if g.blind==2{draw_text(g.boss_name(),50.0,221.0,15.0,rgb(0xE77C91));draw_text(g.boss_rule(),50.0,244.0,12.0,rgb(0xC1C6DA));}else{draw_text(if g.blind==0{"A warm-up hand."}else{"The stakes rise."},50.0,223.0,13.0,rgb(0xBFC4D8));}draw_rectangle(49.0,270.0,206.0,2.0,rgba(0xABB4CF,75));draw_text("SCORE",50.0,301.0,13.0,rgb(0xBFC4D8));draw_text(&format!("{}",g.score),50.0,339.0,32.0,rgb(0xF4D17B));draw_text(&format!("TARGET  {}",g.target),50.0,366.0,14.0,rgb(0x8DE0BC));let ratio=(g.score as f32/g.target.max(1)as f32).min(1.0);draw_rectangle(50.0,381.0,204.0,12.0,rgb(0x101326));draw_rectangle(50.0,381.0,204.0*ratio,12.0,rgb(0x68D2B5));draw_rectangle_lines(50.0,381.0,204.0,12.0,1.0,rgb(0x7A819B));draw_text("HANDS LEFT",50.0,431.0,13.0,rgb(0xBFC4D8));draw_text(&format!("{}",g.hands),207.0,432.0,22.0,rgb(0xF4D17B));draw_text("DISCARDS",50.0,468.0,13.0,rgb(0xBFC4D8));draw_text(&format!("{}",g.discards),207.0,469.0,22.0,rgb(0xF4D17B));draw_text("LAST HAND",50.0,520.0,12.0,rgb(0xBFC4D8));draw_text(&g.last_hand,50.0,544.0,16.0,rgb(0xF3D17C));draw_text(&format!("+{}",g.last_gain),50.0,570.0,18.0,rgb(0x8DE0BC));draw_text("SPACE PLAY / BKSP DISCARD",50.0,610.0,10.0,rgb(0xAEB4C7));panel(292.0,108.0,956.0,285.0,"THE FELT");draw_rectangle(313.0,145.0,914.0,225.0,rgb(0x254C4A));draw_rectangle(320.0,152.0,900.0,211.0,rgb(0x285956));for i in 0..18{let x=340.0+i as f32*50.0;draw_line(x,160.0,x-40.0,355.0,1.0,rgba(0xBDE0B6,13));}draw_circle(770.0,257.0,91.0,rgba(0xD0B879,16));draw_circle_lines(770.0,257.0,91.0,2.0,rgba(0xD9C78D,45));draw_text("MISDEAL",713.0,250.0,25.0,rgba(0xE6D59F,100));draw_text(&g.message,350.0,341.0,13.0,rgb(0xE8DDAF));draw_text("YOUR JOKER RACK",312.0,420.0,12.0,rgb(0xB9C0D6));if g.jokers.is_empty(){draw_text("No jokers yet. Clear this blind to visit the shop.",485.0,452.0,14.0,rgb(0xA4ADC5));}else{for(i,j)in g.jokers.iter().enumerate(){draw_joker(j,312.0+i as f32*180.0,430.0,166.0,58.0,false);}}draw_text("YOUR HAND",312.0,510.0,12.0,rgb(0xB9C0D6));let n=g.hand.len().max(1);let step=if n>7{98.0}else{106.0};let start=312.0+(914.0-(n as f32-1.0)*step-90.0)*0.5;for(i,c)in g.hand.iter().enumerate(){let x=start+i as f32*step;draw_card(*c,x,520.0,90.0,126.0,hit(mx,my,x,520.0-if c.selected{16.0}else{0.0},90.0,126.0),t);}draw_text("SELECT UP TO FIVE CARDS",315.0,675.0,11.0,rgb(0xAEB4C7));}
fn draw_shop(g:&Game){hud(g);panel(32.0,112.0,1216.0,520.0,"THE AFTER-HOURS SHOP");draw_text("SPEND YOUR CASH. BUILD A STRANGE LITTLE ENGINE.",64.0,167.0,16.0,rgb(0x8DE0BC));draw_text("JOKERS",95.0,218.0,15.0,rgb(0xF0D183));draw_text("Each Joker permanently changes your scoring for this run.",95.0,240.0,13.0,rgb(0xBFC4D8));for i in 0..2{let x=100.0+i as f32*340.0;let y=270.0;if let Some(j)=g.offers.get(i){draw_rectangle(x+5.0,y+7.0,270.0,215.0,rgba(0x050612,170));draw_rectangle(x,y,270.0,215.0,rgb(0x292A48));draw_rectangle(x+8.0,y+8.0,254.0,199.0,rgb(0x373854));draw_rectangle(x+8.0,y+8.0,254.0,7.0,j.tint());draw_text("JOKER",x+25.0,y+52.0,15.0,j.tint());draw_text(j.name,x+25.0,y+92.0,21.0,rgb(0xFFF1D6));draw_text(j.desc,x+25.0,y+126.0,14.0,rgb(0xBEC4D9));draw_text(&format!("COST {}",j.cost),x+25.0,y+168.0,18.0,rgb(0x8DE0BC));draw_text(if g.bought[i]{"PURCHASED"}else{"CLICK TO BUY"},x+25.0,y+198.0,12.0,if g.bought[i]{rgb(0x8DE0BC)}else{rgb(0xE3DAB8)});}}draw_text("YOUR JOKERS",820.0,218.0,15.0,rgb(0xF0D183));if g.jokers.is_empty(){draw_text("Your rack is empty.",820.0,252.0,14.0,rgb(0xBFC4D8));}else{for(i,j)in g.jokers.iter().enumerate(){draw_joker(j,820.0,270.0+i as f32*65.0,350.0,54.0,g.selected_joker==Some(i));}}draw_text(&g.message,100.0,565.0,14.0,rgb(0xE9D9A6));draw_text("SELL A SELECTED JOKER FOR $3. MAXIMUM RACK SIZE: 5.",100.0,596.0,11.0,rgb(0xAEB4C7));}
fn draw_menu(t:f64){logo(390.0,225.0,1.45);draw_text("A POKER ROGUELIKE ABOUT ONE MORE HAND.",390.0,375.0,18.0,rgb(0xD1D2E0));draw_text("BUILD YOUR DECK. BREAK THE ODDS. OUTPLAY THE HOUSE.",390.0,404.0,12.0,rgb(0x8EDCC4));draw_card(Card{rank:14,suit:0,selected:false},220.0,250.0,110.0,155.0,false,t);draw_card(Card{rank:7,suit:3,selected:false},285.0,270.0,110.0,155.0,false,t);draw_card(Card{rank:10,suit:1,selected:false},350.0,245.0,110.0,155.0,false,t);draw_text("ORIGINAL PIXEL ART / OFFLINE / SINGLE PLAYER",390.0,450.0,11.0,rgb(0xAEB4C7));}
fn draw_help(){panel(110.0,105.0,1060.0,545.0,"HOW TO PLAY MISDEAL");let rows=[("01  BUILD A HAND","Select up to five cards from your eight-card hand. Make pairs, flushes, straights and more."),("02  SCORE THE BLIND","Each blind has a target. Your hand's chips are multiplied by its Mult and Joker bonuses."),("03  MANAGE YOUR TURNS","You begin with four hands and three discards. Run out of hands before the target and the run ends."),("04  SHOP BETWEEN BLINDS","Clear a blind to earn cash. Buy Jokers, reroll the shelf, or sell a Joker for $3."),("05  SURVIVE THE ANTES","Every Ante has a Small Blind, Big Blind, and Boss Blind. Beat all eight to win."),("BOSS BLINDS","Every boss bends the rules. Read its effect in the left panel before playing."),("CONTROLS","Mouse select. 1-8 toggle. SPACE / ENTER play. BACKSPACE discard. R sorts. ESC pauses.")];let mut y=180.0;for(a,b)in rows{draw_text(a,155.0,y,17.0,rgb(0xF0D183));draw_text(b,155.0,y+25.0,13.0,rgb(0xC5CADB));y+=62.0;}}
fn draw_settings(g:&Game){panel(250.0,150.0,780.0,410.0,"SETTINGS");draw_text("SCREEN SHAKE",325.0,265.0,18.0,rgb(0xF0D183));draw_text(if g.shake{"ON"}else{"OFF"},835.0,265.0,18.0,rgb(0x8DE0BC));draw_text("CRT SCANLINES",325.0,345.0,18.0,rgb(0xF0D183));draw_text(if g.scanlines{"ON"}else{"OFF"},835.0,345.0,18.0,rgb(0x8DE0BC));draw_text("All visuals are generated locally. No external downloads or accounts.",325.0,425.0,13.0,rgb(0xBFC4D8));}
fn draw_end(title:&str,sub:&str,score:u64,ante:u8){draw_text(title,315.0,270.0,58.0,rgb(0xF4D17B));draw_text(sub,320.0,320.0,19.0,rgb(0xD6D8E4));draw_text(&format!("FINAL ANTE {}     BEST HAND SCORE {}",ante.min(MAX_ANTE),score),320.0,375.0,17.0,rgb(0x8DE0BC));draw_text("THE HOUSE WILL DEAL AGAIN.",320.0,425.0,13.0,rgb(0xBFC4D8));}
fn mouse_virtual()->(f32,f32,f32){let s=(screen_width()/W).min(screen_height()/H);let ox=(screen_width()-W*s)*0.5;let oy=(screen_height()-H*s)*0.5;let(mx,my)=mouse_position();((mx-ox)/s,(my-oy)/s,s)}
fn conf()->Conf{Conf{window_title:"MISDEAL - The House Always Deals".into(),window_width:1280,window_height:720,window_resizable:true,high_dpi:true,sample_count:1,..Default::default()}}
#[macroquad::main(conf)]async fn main(){let mut g=Game::new();loop{let t=get_time();let(mx,my,s)=mouse_virtual();let ox=(screen_width()-W*s)*0.5;let oy=(screen_height()-H*s)*0.5;set_camera(&Camera2D{target:vec2(W*0.5,H*0.5),zoom:vec2(2.0/W,2.0/H),viewport:Some((ox as i32,oy as i32,(W*s)as i32,(H*s)as i32)),..Default::default()});
match g.screen{
Screen::Menu=>{if button("START RUN",390.0,500.0,220.0,56.0,mx,my,true){g.start()}if button("HOW TO PLAY",630.0,500.0,180.0,56.0,mx,my,true){g.screen=Screen::Help}if button("SETTINGS",830.0,500.0,150.0,56.0,mx,my,true){g.screen=Screen::Settings}},
Screen::Playing=>{if is_key_pressed(KeyCode::Escape){g.screen=Screen::Paused}for i in 0..8{let k=match i{0=>KeyCode::Key1,1=>KeyCode::Key2,2=>KeyCode::Key3,3=>KeyCode::Key4,4=>KeyCode::Key5,5=>KeyCode::Key6,6=>KeyCode::Key7,_=>KeyCode::Key8};if is_key_pressed(k){g.toggle(i)}}if is_key_pressed(KeyCode::Space)||is_key_pressed(KeyCode::Enter){g.play()}if is_key_pressed(KeyCode::Backspace){g.discard_selected()}if is_key_pressed(KeyCode::R){g.sort()}let n=g.hand.len().max(1);let step=if n>7{98.0}else{106.0};let start=312.0+(914.0-(n as f32-1.0)*step-90.0)*0.5;for i in 0..g.hand.len(){let x=start+i as f32*step;if hit(mx,my,x,500.0,90.0,146.0)&&is_mouse_button_pressed(MouseButton::Left){g.toggle(i)}}if button("PLAY HAND",850.0,650.0,150.0,48.0,mx,my,g.selected()>0){g.play()}if button("DISCARD",1015.0,650.0,120.0,48.0,mx,my,g.selected()>0&&g.discards>0&&!(g.blind==2&&g.boss_id()==4)){g.discard_selected()}if button("SORT",1150.0,650.0,90.0,48.0,mx,my,true){g.sort()}},
Screen::Shop=>{for i in 0..2{let x=100.0+i as f32*340.0;if hit(mx,my,x,270.0,270.0,215.0)&&is_mouse_button_pressed(MouseButton::Left){g.buy(i)}}for i in 0..g.jokers.len(){let y=270.0+i as f32*65.0;if hit(mx,my,820.0,y,350.0,54.0)&&is_mouse_button_pressed(MouseButton::Left){g.selected_joker=if g.selected_joker==Some(i){None}else{Some(i)}}}if button("REROLL $5",100.0,650.0,150.0,48.0,mx,my,g.money>=5){g.reroll()}if button("SELL SELECTED $3",270.0,650.0,200.0,48.0,mx,my,g.selected_joker.is_some()){g.sell()}if button("CONTINUE",1010.0,650.0,220.0,48.0,mx,my,true){g.leave_shop()}if is_key_pressed(KeyCode::Escape){g.leave_shop()}},
Screen::Help=>{if button("BACK",1000.0,650.0,150.0,48.0,mx,my,true){g.screen=Screen::Menu}},
Screen::Settings=>{if button("TOGGLE SHAKE",325.0,460.0,190.0,48.0,mx,my,true){g.shake=!g.shake}if button("TOGGLE SCANLINES",540.0,460.0,210.0,48.0,mx,my,true){g.scanlines=!g.scanlines}if button("BACK",900.0,620.0,150.0,48.0,mx,my,true){g.screen=Screen::Menu}},
Screen::Paused=>{if button("RESUME",430.0,430.0,180.0,54.0,mx,my,true){g.screen=Screen::Playing}if button("HOW TO PLAY",630.0,430.0,180.0,54.0,mx,my,true){g.screen=Screen::Help}if button("QUIT TO TITLE",830.0,430.0,190.0,54.0,mx,my,true){g.screen=Screen::Menu}if is_key_pressed(KeyCode::Escape){g.screen=Screen::Playing}},
Screen::GameOver|Screen::RivalWon|Screen::Victory=>{if button("PLAY AGAIN",480.0,500.0,190.0,54.0,mx,my,true){g.start()}if button("MAIN MENU",695.0,500.0,170.0,54.0,mx,my,true){g.screen=Screen::Menu}}
}
background(t);match g.screen{Screen::Menu=>draw_menu(t),Screen::Playing=>draw_play(&g,mx,my,t),Screen::Shop=>draw_shop(&g),Screen::Help=>draw_help(),Screen::Settings=>draw_settings(&g),Screen::Paused=>{draw_play(&g,mx,my,t);draw_rectangle(0.0,0.0,W,H,rgba(0x090A18,190));draw_text("RUN PAUSED",475.0,330.0,44.0,rgb(0xF4D17B));draw_text("The table will wait.",520.0,370.0,15.0,rgb(0xD5D7E4));},Screen::GameOver=>draw_end("BUSTED.","The house kept its table. You ran out of hands.",g.score,g.ante),Screen::RivalWon=>draw_end("OUTPLAYED.","The Housebot reached the target before you.",g.score,g.ante),Screen::Victory=>draw_end("HOUSE BROKEN!","Eight Antes cleared. You own the table now.",g.score,MAX_ANTE)}
match g.screen{
Screen::Menu=>{draw_button("START RUN",390.0,500.0,220.0,56.0,mx,my,true);draw_button("HOW TO PLAY",630.0,500.0,180.0,56.0,mx,my,true);draw_button("SETTINGS",830.0,500.0,150.0,56.0,mx,my,true);},
Screen::Playing=>{draw_button("PLAY HAND",850.0,650.0,150.0,48.0,mx,my,g.selected()>0);draw_button("DISCARD",1015.0,650.0,120.0,48.0,mx,my,g.selected()>0&&g.discards>0&&!(g.blind==2&&g.boss_id()==4));draw_button("SORT",1150.0,650.0,90.0,48.0,mx,my,true);},
Screen::Shop=>{draw_button("REROLL $5",100.0,650.0,150.0,48.0,mx,my,g.money>=5);draw_button("SELL SELECTED $3",270.0,650.0,200.0,48.0,mx,my,g.selected_joker.is_some());draw_button("CONTINUE",1010.0,650.0,220.0,48.0,mx,my,true);},
Screen::Help=>draw_button("BACK",1000.0,650.0,150.0,48.0,mx,my,true),
Screen::Settings=>{draw_button("TOGGLE SHAKE",325.0,460.0,190.0,48.0,mx,my,true);draw_button("TOGGLE SCANLINES",540.0,460.0,210.0,48.0,mx,my,true);draw_button("BACK",900.0,620.0,150.0,48.0,mx,my,true);},
Screen::Paused=>{draw_button("RESUME",430.0,430.0,180.0,54.0,mx,my,true);draw_button("HOW TO PLAY",630.0,430.0,180.0,54.0,mx,my,true);draw_button("QUIT TO TITLE",830.0,430.0,190.0,54.0,mx,my,true);},
Screen::GameOver|Screen::RivalWon|Screen::Victory=>{draw_button("PLAY AGAIN",480.0,500.0,190.0,54.0,mx,my,true);draw_button("MAIN MENU",695.0,500.0,170.0,54.0,mx,my,true);}
}
if g.scanlines{for y in(0..720).step_by(4){draw_rectangle(0.0,y as f32,W,1.0,rgba(0x05040D,36));}}set_default_camera();next_frame().await;
}}