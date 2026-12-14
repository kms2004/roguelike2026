## Definicje
### Statystyki
  Używam naprzemniennie nazw angielskich z dużych liter (np. STRENGTH) oraz nazw polskich (np. siła).
### Kości
  Znaczenie ilości kości jest oczywiste - to ile ich jest jest.
  Siła kości odnosi się do jej ilości ścian - niska siła oznacza mało ścian, wysoka(/duża?) siła oznacza wiele ścian. 
  Podstawa kości oznacza wartość stałą przypisaną danej kości dodawaną do wyników losowości (patrz [[#Losowość]])

## Losowość
  Losowość w właściwym przebiegu gry (poza generowaniem, etc.) podlega pod kości.
Każdy rzut opisuje struktura DiceSet, reprezentowalna jako (A| )(+BdC)*
(A| ) oznacza opcjonalną wartość stałą
(+BdC)* oznacza dowolną (włącznie z brakiem) ilość B rzutów kością C-ścienną.
Powyższa formuła nie zakłada unikalności wystąpień kości o danych ścianach.
Zakłada jednak co najwyżej jedno wystąpienie  wartości stałej, będącej pierwszym elementem.
Wynik rzutu zawiera się w [A+sum(B),A+sum(B*C)], gdzie sum(B) oznacza sumę wszystkich ilości danych kości, a sum(B*C) sumę iloczynów ilości kości oraz jej ilości ścian.
Wynik każdego "pod-rzutu" podlega symulacji funcją MLCG której wynik jest poddany operacji modulo.
Wynikiem rzutu jest suma "pod-rzutów" zwiększona o ilość kości oraz wartość stałą.

### Bronie a losowość
  Rodzaj broni powinien dyktować nie tylko statystykę używaną jako modyfikator, ale również sposób projektowania kości.
Nie rozważamy tutaj czy broń trafia, tylko efektywność samego ataku.
**TODO** Rozważ ten podział lepiej, uargumentuj go.
Wstępnie:
Bronie proste - udeża z większą siłą regularniej  - wiele kości o niskiej sile z niską podstawą.
Bronie lekkie - większa losowość z podstawą - mało kości o średniej/wysokiej sile z średnią podstawą.
Bronie dystansowe - niska losowość z wysoką podstawą - mało kości o małej sile z średnią/wysoką podstawą.
Bronie magiczne - średnia losowość z średnią podstawą - mała ilość kości o średniej sile z średnią podstawą.

## Opis walki
### Rodzaje broni
#### Bronie proste
Bronie w tej kategorii powinny cechować się konceptualną cieżkością i opcjonalnie prostotą użytku.
Maczugi, topory, miecze rodzaji gladius, claymore, miecze długie leżą w tej kategorii.
#### Bronie dystansowe
Łuki, kusze, bronie rzucane.
Nie wliczają się bronie magiczne o dużym zasięggu.
#### Bronie lekkie
Bronie które mają konceptualnie lekką wagę, opierające się na precyzji w celu poprawnego użycia.
Bicze, rapiery, szable.
#### Bronie magiczne
Z założenia każda prawdziwa "Broń magiczna" to narzędzie którego efektywność dyktuje magia.
Niezależnie od tego czy dana broń to księga zaklęć, które mają powodować z perspektywy lore-u magiczny pocisk,
  czy magiczna maczuga, zakładamy że efekt magii tłumaczy potencjalne nieścisłości.
Tzn. w.w. magiczna maczuga nie powinna być efektywna w rękach kogoś o niskiej inteligencji niezależnie od posiadanej siły.
 
### Statystyki
  Podczas walki najważniejsze statystyki to Dexterity, Strength oraz Inteligence.
  Każdy rzut ponadto podlega modyfikatorom w formie stałej wartości.
#### 1 Faza - trafienie
  Dexterity służy do dwóch rzutów (broniący i atakujący), których porównanie decyduje czy atak trafił.
  Rzut atakującego musi co najmniej zrównać się z rzutem broniącego aby trafić.
  #### 2 Faza - obrażenia
  Obrażenia zależą od statystyki którą kieruje się używana przez atakującego broń.
  Bronie "proste" powinny stosować Strength
  Bronie "dystansowe"/"lekkie" powinny stosować Dexterity
  Bronie "magiczne" powinny stosować Inteligence

## Cechy Łotropodobności
  Celem tej sekcji jest porównanie docelowego stanu gry do założeń poznanych podczas zajęć.
### Generowanie losowego środowiska
### Trwała śmierć / trwałe konsekwencje
  Gra docelowo ma nie zapisywać trwale danych, ewentualne ożywienie gracza powinno być efektem trudnego do zdobycia przedmiotu o ograniczonej ilości użyć.
### Turowość
  Wszystkie aktualnie wczytane istoty (wliczając gracza) będą zawierały się w kolejce czynności, pozycja w kolejce zależy od oczekiwanego czasu zakończenia czynności.
Rozważam czynności długie i przerywalne (efekt w innej turze niż początek wykonywania) oraz krótkie (odstęp istnieje, ale efekt w tej samej turze).
### Plansza/mapa oparta o siatkę
  Plansza gry jest oparta o dwuwymiarowy wektor wartości całkowitych jako pozycja.
Implementacje zachowań powinny opierać się o założenia siatki realizowanej powyższymi wektorami zgodnie z metodą manhattańską.
### Niemodalność
  Nie wliczając ekranu tworzenia postaci, całość gry powinna odbywać się w ekranie złożonym z trzech sekcji.
Główną sekcją jest świat gry z perspektywy gracza.
Prawa sekcja stanowi interfejs gry, gdzie gracz może rozpoczynać użycie umiejętności aktywnych, używać przedmiotów, zaklęć oraz przypisywać punkty umiejętności, etc.
Dolna sekcja stanowi log gry, podawane są tam wyniki działań, obserwacji, pytania do gracza, etc.
### Złożoność
### Zarządzanie zasobami / ekwipunkiem
  Zarządzenie zasobami w ramach interakcji w menu ekwipunku (prawa sekcja ekranu gry), używanie niektórych przedmiotów może wymagać wybrania pola w sekcji głównej ekranu (świecie gry).
Stworzenia mogą mieć wyposażoną broń używaną w prostych atakach, noszone ubrania oraz akcesoria (aktualnie nieustalone detale).
### Hack'n'slash / walka
  Walka ma składać się z prostych ataków wykonywanych próbą "wchodzenia" na wroga, oraz złożonych ataków wywoływanych z listy umiejętności aktywnych oraz listy zaklęć.
Złożone ataki wymagają wybrania z prawej sekcji ekranu gry oraz (niekoniecznie) wybrania celu w świecie gry.
### Eksploracja i odkrywanie
  Docelowo generowany świat powinien zawierać dodatkowe elementy nieobowiązkowe do głównej progresji.
Powinny być to zarówno znajdywalne przedmioty, dodatkowe grupy wrogów (potencjalnie "pilnujące" przedmiotów) lub częściowo predefiniowane interakcje.
Rozważam postacie niezależne wstępnie pokojowe względem gracza, które mogą oferować wymiany (pojedyncze oferty czy pełniejszy handel?), naukę umiejętności ("sekretne" klasy?), zadania, punkty nauki etc.
Punkty nauki i umiejętności mogą być dostępne jedynie w ramach wykonania wyzwania, uratowania postaci niezależnej zanim umrze (zapauzowani wrogowie?, scena aktywowana gdy gracz będzie w pobliżu?).
### Jeden gracz i jedna postać
  Nie zakładam żadnych opcji rozgrywki dla wielu graczy.
Rozpoczęcie gry poprzedza stworzenie postaci, wymiana całości postaci lub (regularna?) zmiana kontrolowanej postaci jest niemożliwa w ramach rozgrywki.
Aktualnie zostawiam możliwość umiejętności czasowo przejmujących kontrolę nad inną postacią, lecz nie zakładam tego implementować.
### Potwory podobne do bohatera
  Postać gracza powinna nie wyróżnać się niczym poza byciem wybraną jako gracz.
Cechy wyróżniające potwory powinny być teoretycznie dostępne graczowi jako część tych samych systemów co posiada gracz (klasy, przedmioty).
Praktycznie gracz nie powinien móc uzyskać klas dedykowanych potworom jako stały element postaci.
Przykładowo, jeżeli zaimplementuje zaklęcia czasowo zmieniające postać gracza w "słabszą formę", tymczasowo dane odnoście rasy gracza powinny być zastąpione przykładową rasą szczura.
Tego typu "klątwy" efektywnie nadawały by tymczasowo graczowi cechy potwora.
### Wyzwanie taktyczne
  Wcześniej wspomniany system złożonych ataków powinien skompliować przebieg walki.
Ponadto użycie przedmiów i wcześniejsza aplikacja długotrwałych efektów powinna sama w sobie uczynić walkę bardziej taktyczną.
### Wyświetlanie ASCII
  Gra w pełni w terminalu, wyświetlanie znakami ASCII potencjalnie rozbudowane o Unicode.
Zakładam kody ANSI jako nie rozmywające głównego korzystania z ASCII.
Nie zakładam blokowania użycia znaków Unicode, lecz mogę ograniczyć się do ASCII w własnej imlementacji danych gry.
### Podziemia
  Z perspektywy rozgrywki, gracz ma znajdywać się w serii ograniczonych przestrzenie pomieszczeń.
Połączenia między nimi będą realizowane poprzez interakcje z określonymi obiektami środowiska.
Z perspektywy narracji gry, gracz jest zmuszony do przeszukiwania ruin należących dawniej do antycznego czarodzieja (potencjalny boss?).
Rozważam rozbudowanie typów środowiska o dostępne przez magiczne wrota polany i obszary naturalne.
Będą dalej jednak ograniczone przez bliżej nieokreślone ściany (klify, gęste zarośla?)
### Liczby
  Jawnym dla gracza mają być wyniki ataków, szanse tych wyników (zarówno losowe co bazowe), etc.
Rozwój umiejętności poprzez odblokowywanie punktami.
Rozważam dodanie systemu "biegłości", gdzie gracz może dążyć do wyraźnie określonych progów dający bonusy.
Przykładowo, po 200 użyciach broni danej kategorii (np. miecz), bazowa wartość zadawanych obrażeń może wzrosnąć dla każdej broni z tej kategorii.
Wiele progów może dawać inne bonusy, tzn. np. pierwszy jak wyżej, drugi zwiększa szansę trafienia, trzeci podnosi możliwy człon losowy ataku, etc.
### Nieliniowość
  Podczas rozpoczęcia rozgrywki gra powinna wygenerować graf wszystkich przebywalnych pomieszczeń, aby zapewnić więcej niż jedną poprawną drogę do ostatniej komnaty.
Ponadto dodatkowe pomieszczenia powinny być dodane po tym, potencjalnie ukryte przejścia między sekcjami głównych dróg.

  Rozwój postaci powinien być nieliniowy przez otwarty dostęp do pobocznych klas postaci (oraz potencjalnych "sekretnych" jak w [[#Eksploracja i odkrywanie]]), dostęp do wielu rodzaji broni oraz zaklęć.
Każda główna droga powinna mieć ograniczoną ilość dodatkowych pokoi, które pozwalają na naukę zaklęć dla postaci z klasą (klasami) magicznymi, dostępne zaklęcia powinny być losowe w ramach pokoi oraz danej rozgrywki.

  Progres w ramach drogi do ostatniej komnaty powinien zbierać się w pokojach z bossami lub większymi grupami wrogów. Ilość takich pokoi powinna być większa niż minimalna ilość jaką trzeba przebyć celem przejścia gry.
Tymsamym dokładne doświadczenie gracza powinno zależeć od tego jaką drogę wybierze i czy planuje przebyć ich więcej.
Docelowo droga "do przodu" powinna być jakoś implikowana graczowi, by takie "cofanie się" mogło być zapobiegnięte jeżeli gracz jest uważny.

  Docelowo niektóre drogi "do tyłu" powinny być zablokowane celem zachowania balansu gry.
Ewentualnie znaczne różnice w ilości doświadczenia dostawanego od potworów na różnych etapach rozgrywki powinny zmiejszyć wpływ przejścia wszystkich możliwych dróg.
Tzn. zdobycie już X poziomów w ramach jednej trasy powinno podnieść wymagania na następne poziomy dość by przejście wszystkich tras podniosło poziom nieznacznie.
### Dużo zawartości
  Zawartość gry będzie ładowalna z plików tekstowych, lista klas, przedmiotów i umiejętności oraz (dokładne) zasady generowania świata mają być niezależne od pliku wykonywalnego gry.
Chce uczynić dodawanie nowej zawartości proste celem dodawania dużej ilości zawartości przez upłynięciem termiu oddania projektu.
Definiowana zawartość powinna zawierać elementy częściowo losowe (tzn lista imion dla "poprzednich właścicieli" lepszych przedmiotów / artefaktów), zakresy statystyk, etc.
### Losowość wyników
  Wyniki ataków oraz skuteczność efektów powinna zależeć od losowych wyników na które mogą wpływać statystki gracza.
Napotyka przedmioty będą losowo generowane na podstawie predeterminowanych zakresów dla przedmiotu oraz tablic możliwych do zdobycia przedmiotów.
Dostępne klasy mogą zależeć od napotkanych przedmiotów odblokowujących je.
### Rozwój bohatera
  Postać gracza powinna posiadać rasę, która definiuje jej wzrost statystyk w ramach podnoszenia poziomu.
Docelowo niektóre rasy mają mieć zamiast tego rasowe drzewko umiejętności, gdzie statystki rosną wraz z ilością punktów umiejętności oraz w ramach konkretnych umiejętności.
Celem balansu statyczny wzrost ma być wolniejszy niż dla prostych ras (nie mających drzewka umiejętności), lecz wspomagany umiejętnościami aktywnymi i pasywnymi.

  Gracz powinien móc wybrać klasę startową oraz (jeżeli zaimplementowany) niski poziom biegłości w powiązanych kategoriach (np wojownik i walka mieczem lub toporem lub włócznią, etc).
Podczas rozgrywki gracz powinien móc dodawać punkty do nie-aktywnych klas postaci, tym samym je aktywując.
Gracz nie będzie ograniczony do jednej klasy, aktualnie nie planuje limitu tego typu pozwalając na teoretyczne odblokowanie tylu klas ile starczy punktów.
Późniejsze umiejętności aktywne i pasywne klas mają być silniejsze, więc powyższa taktyka powinna być conajmniej odradzana.
Ilość dostępnych punktów rozwoju w ramach przejścia jednej ścieżki i dodatkowych pokoi powinna pozwalać na rozwijanie co najmniej dwóch drzewem w jakimś stopniu.
### Imersja, klimat, atmosfera
  Nie znam się. Liczę utworzyć atmosferę zgodną z opisem w [[#Podziemia]], lecz nie mam puktu odniesienia jak do tego dążyć w efektywny sposób.
### Ściśle określone warunki zwycięstwa
  Pierwszy pokój gry powinien zaczynać się od "rozmowy" z strażnikiem, który podaje graczowi informację co ma osiągnąć.
Rozważam możliwość walki ze strażnikami po wykonaniu zadania (odzyskania określonego przedmiotu, który zawsze będzie w ostatniej komnacie).
Dokładny cel podany ma mieć formę "odnajdź w ruinach przedmiot X i przynieś go nam by odzyskać wolność".
Przedmiot X powinien być generowany z listy artefaktów i mieć przypisane imie dawnego właściciela ruin (wiele imion?)

## Bestiariusz
Poniższy spis stworów gry jest spisany głównie w języku polskim.
Moja gra aktualnie nie ma w planach wspierania języka polskiego.
Stąd nazwy stworzeń nie są tłumaczone, ich opisy z kolei nie są aktualnie elementem rozgrywki i są w języku polskim.
Nazwy frakcji (będące również kategoriami) są w języku angielskim.
W chwili pierwotnego spisywania gra nie ma zaimplementowanych klas ani umiejętności, przedmioty i rasy reprezentują docelową siłę.
Nie ma również zaimplementowanych poziomów, ani tymsamym skalowania statystyk z tytułu rasy.
Poniższa treść może nie odzwierciedlać aktualnych danych gry, z uwagi na powyższe braki.
Siła wrogów jest proporcjonalna do przeciętnego podróżnia (nikt słabszy nie wejdzie do ruin, byłoby to absurdalne).
0 - brak zagrożenia pojedynczo
1 - lekkie zagrożenie
2 - ekwiwalent podróżnika
3 - spore zagrożenie
4 - śmiertelne zagrożenie
Powyższy indeks towarzyszy nazwie stworzenia.

### Bandits
  Grupa ludzi (może kiedyś i innych ras?), która przeszukuje ruiny w poszukiwaniu skarbu.
Wielu z nich uznaje to miejsce za swój dom nie mając lepszego miejsca do odpoczęcia.
#### Dog (1)
  Grupom bandytów towarzyszą psy, nie stanowią znacznego zagrożenia dla gracza, lecz nie powinno się ich lekceważyć.
#### Bandit (2)
  Większość bandytów nie jest szczególnie specjalna, wyposażeni w broń i wprawieni w walce z przewagą liczebną.
Podróżują w małych grupach w początkowych poziomach ruin.
#### Bandit Captain (3)
  Dowódca grupy bandytów, w ruinach często pozostaje z mniejszą obstawą.
### Dungeon
  Same ruiny oferują swoich naturalnych mieszkańców.
Wiele stworzeń znalazło nowy dom, gdy dawne zaklęcia, utrzymujące komnaty czystymi, padło ofiarą czasu.
#### Rat (0)
  Zwykły szczór...
#### Rat King (2)
  Około osiem (żywych) szczórów złączonych ogonami, może i drugie tyle martwych jest ciągnięte dalej przez grupę.
### Dragonoid
  Smokopodobne stworzenia na usługach silniejszych panów, i sami władcy tego ludu spotykani w najgłębszych zakamarkach.
Można znaleźć słabsze osobniki smoczej rasy strzegących przejść w dół.
Zaś na służących składają się Kobolty; niskie, jaszczurowane, ledwo rozumne stwory.
#### Kobolt (1)
  Najsłabszy z członek hierarchi którego można napotkać, zwykły pracownik fizyczny.
Niewyposażony zwykle w nic poza pazurami.
O dziwo, można znaleźć jedynie dorosłe osobniki, małe zdają się umykać uwadze podróżników.
#### Kobolt Guard (2)
  Przeszkolony strażnik towarzyszący grupie robotników, strzegą ich przed bandytami i zwykle występują w parach.
Ich zadanie niestety sprowadza się zwykle do zablokowanie drogi bandytom, by lżej wyposażeni robotnicy mogli zawiadomić panów...
#### Lesser Dragon (4)
  Prawdziwy, choć słaby, smok - jest ich wiele w ruinach, lecz napotkanie dwóch w jednym miejscu to ewenement.
Dalej stanowi wielke zagrożenie dla większości stworzeń jakie mogą go napotkać.
### Goblins
  Rozumni mieszkańcy ruin, przeciętny Kobolt jest równie inteligentny co dziecko tego bardziej społecznego gatunku.
Dorosły goblin jest niegorszy od człowieka w rozumowaniu, lecz nie są oni bliscy edukacji.
Tworzą kolonie utrzymujące stałe pozycje w ruinach mimo braku silniejszych członków mogących usunąć silniejsze zagrożenia jak smoki czy wampiry.
Inne "frakcje" zwykle nie naruszają ich terytoriów znając zagrożenie przewagi liczebnej tej grupy.
#### Goblin Child (0)
  Podróżnicy, którzy złożyli podarunek napotkanym goblinom mogą z czasem dostać wstęp do kolonii i napotkać młodszych członków gromady.
Niektórzy podjęli się innego podejścia i eliminując wszystkich członków zarostków koloni, zanim mogą się one rozszerzyć...
#### Goblin (1)
  Przeciętny członek gobliniej gromady, swoją pracą dokłada się do przetrwania swoich.
Niektórzy z nich mogą okazać się skorzy do handlu, rozumiejąc wartość i potencjał złotych monet.
Czasami nazywani zwiadowcami, gdy opuszczają grupę by zbadać krótki odcinek tunelu... większość poróżników odnosi się tak do każdego napotkanego nie-wojownika.
#### Goblin Warrior (2)
  Strażnik kolonii, ich grupy strzegą bram oraz grup pracowników mających zbierać materiały poza nią.
Są gotowi poświęcić się, by pracownicy wrócili do kolonii nie sprowadząjąc ze sobą zagrożenia.
#### Goblin Chieftan (3)
  Wódź kolonii, przewodniczy w obronie atakowanej kolonii, lecz na co dzień jest zajęty jej prowadzeniem.
  
### Undead
  Nieumarli stanowią wynik zbierania się sił nieczystych oraz energii magicznej w jednym miejscu.
Dawny pan dzisiejszych ruin zbierałby tą energię by wykorzystać w celowych (czasami dalej kroczących korytarzami) eksperymentach na zwłokach.
Niestety istoty natchnione tą siłą dążą opuścić ruiny z niewiadomych przyczyn, na szczęście nie są w tym skuteczni.
#### Broken Skeleton (0)
  Szkielet który z upływem czasu lub obrażeń czołga się wzdłóz podłóg wczesnych komnat.
Zwykle jest bliski osiągnięcia celu swoich pobratymców - lecz niezdolny wiele zrobić napotykając kolejną przeszkodę.
#### Skeleton (1)
  Każde ciało z czasem powstanie na nowo, te które zbierały w sobie siłę przez lata pozostają bez tkanek miękkich.
Nie są również szczególnie silne.
#### Zombie (2)
  Gdy podróżnik pada w walce z nieumarłymi, energia która opuściła ciała jego wrogów prędko znajduje miejsce w nim samym.
Będą skarbnicą większego natężenia, oraz mając więcej materii w której może się zadomowić - stanowi równe zagrożenie co za życia.
#### Ghost (3)
  Efekt klątw pozostałych w labiryncie, dusza doprowadzona do szaleństwa, dąży do pozbawienia innych życia by posiąść ich ciała.
Duchy są oczywiście nieświadome, że nie jest to możliwe.
#### Corpse Golem (4)
  Efekt eksperymentów sprzed eonów, ogromny zombii złożony z wielu ciał.
Kontynuuje swoją siłę wchłaniając ciała poległych wrogów.

### Wizards
  Choć same ruiny pozostają bez pana, społeczność magiczną intrygują sekrety tego miejsca.
Mimo przez wielu podważanego statusu ruin - często i adektwatnie opisywanych jako raczej jaskinie przeplatane ruinami - wycieczki badawcze są czasami napotykane przez podróżników.
Zaatakowanie czarodzieja może skutkować jedynie śmiercią - choć uczniowie mogą być pokonani przez przeciętnego podróżnika, nauczyciele mogą wezwać wsparcie, które stanowi śmiertelne zagrożenie.
#### Wizard Student (2)
  Uczeń pod opieką nauczyciela, przeszkolony w całkiem skutecznej obronie magicznej.
#### Wizard Teacher (3)
  Opiekun grupy uczniów, przekazuje swoim podopiecznym wiedzę na przykładach.
#### Wizard Field Judge (4)
  Przeszkolony w walce, przybywa na wezwanie nauczycieli by obronić swoich pobratymców.

### Vampires
  Nieumarli podlegający specyficznej klątwie, wyglądają niemal jak żywii, muszą żywić się ich krwią.
#### Vampire Thrall (1)
  Chodzący bank krwii i patrol dla władającego nim Wampira, nie stanowi szczególnego zagrożenia.
#### Vampire (3)
  Zwykły członek swojego klanu, podlegający lordowi dla którego sprowadza żywy posiłek.
Stanowi znaczne zagrożenie dla podróżników.
#### Vampire Lord (4)
  Władca klanu wampirów, zwykle przegląda resztki literatury fragmentu ruin który zamieszkuje.
Podlegające mu Wampiry zajmują się ochroną terytorium i uzyskiwaniem krwii.
